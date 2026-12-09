"""Independent exact-fraction model of the TimeTravel 0.7 contract (tempo and meter maps).

Contract 0.7 adds one optional request member, `changes`: complete definitions (`at.bar`, `tempo`, `meter`,
`beatGrouping`) that take effect at the start of a bar of 2 or more. This file extends `model_0_6.py` (and
through it `model_0_5.py` and `model.py`, none of them edited) with timeline maps exactly as
`contract-proposal.md` (section 3) defines them, in Python `Fraction` only: no floats, no engine code and no
Rust reference model.

  * `Map`: segment 0 (the request's own tempo, meter and grouping) holds from the start of time, through
    every pre-roll bar and bar 1, to the first change; every later segment starts at its exact start time,
    the exact sum of the bar lengths before it. `L` is the end of bar 1,010,000 through the segments.
  * the four measures of section 3.4 (elapsed time, whole notes, bar space, the span count) and their
    inverses, which `offset`, `phase`, `unphase` and `coincidence` use;
  * `unavailableSpans` as runs of bars scoped per operation (section 3.7) and its 10,000-entry cap;
  * every refusal of section 3.1 (the `changes` list) with code, rule or limit, field path and message, and
    the refusals the map adds to the operations (a span count per bar, the terminal window, the cap);
  * `answer(request)`: a result or an error document, serialised exactly as the contract writes it.

A request with no effective `changes` (absent or `[]`) is answered by `model_0_6.answer`, with the version
the request names. `answer_map(request, forced=True)` runs the same request through the map code with one
segment and the 0.6 meaning of the three metadata families; `gate()` checks that it, and `answer`, equal the
200 recorded generated 0.6 results byte for byte, and `gate_section_2()` re-derives every number of section 2
of the proposal.

Standard library only. Nothing here reads or writes a file or starts a process, except `gate()`, which only
reads the frozen record.
"""
import re
import sys
from bisect import bisect_right
from fractions import Fraction as F
from math import gcd

import model as M
import model_0_5 as M5
import model_0_6 as M6
from model import BAR_LIMIT, D127, fl, ce, fr, coord_doc
from model_0_5 import TL5
from model_0_6 import Refusal, error_doc

PRE_ROLL = 1000
LOWEST_BAR = 1 - PRE_ROLL
LAST_BAR = BAR_LIMIT                    # 1,010,000: the last bar a position may be in
CHANGES_LIMIT = 256
ENTRIES_LIMIT = 10_000
POSITIONS = 200_000
BIG = 10 ** 12


# ----------------------------------------------------------------------------- the map
class Seg:
    """One segment: it starts at bar `s` (exact time `T`, span count `C`, whole notes `Wm`) with `tl`."""

    def __init__(self, s, T, tl, C, Wm):
        self.s, self.T, self.tl, self.C, self.Wm = s, T, tl, C, Wm


class Map:
    """The timeline map of a request: segment 0 is the request's own timeline from the start of time."""

    def __init__(self, tl0, changes=()):
        self.rate = tl0.rate
        self.segs = [Seg(1, F(0), tl0, F(0), F(0))]
        for ch in changes:
            prev = self.segs[-1]
            n = ch["bar"]
            T = prev.T + (n - prev.s) * prev.tl.B
            C = prev.C + (n - prev.s) * prev.tl.n
            Wm = prev.Wm + (T - prev.T) / prev.tl.W
            self.segs.append(Seg(n, T, ch["tl"], C, Wm))
        rest = self.segs[1:]
        self._s = [g.s for g in rest]
        self._T = [g.T for g in rest]
        self._C = [g.C for g in rest]
        self._W = [g.Wm for g in rest]
        self._per_bar = {}

    # -- lookups
    def seg_of_bar(self, b):
        return self.segs[bisect_right(self._s, b)]

    def seg_of_time(self, t):
        return self.segs[bisect_right(self._T, t)]

    def seg_of_count(self, x):
        return self.segs[bisect_right(self._C, x)]

    def seg_of_whole(self, m):
        return self.segs[bisect_right(self._W, m)]

    def seg_range(self, k):
        """The inclusive bar range of segment k (the first reaches back through all pre-roll)."""
        lo = -BIG if k == 0 else self.segs[k].s
        hi = BIG if k + 1 == len(self.segs) else self.segs[k + 1].s - 1
        return lo, hi

    def start(self, b):
        g = self.seg_of_bar(b)
        return g.T + (b - g.s) * g.tl.B

    def bar_len(self, b):
        return self.seg_of_bar(b).tl.B

    def spans(self, b):
        return self.seg_of_bar(b).tl.n

    def bar_of(self, t):
        g = self.seg_of_time(t)
        return g.s + fl((t - g.T) / g.tl.B)

    def last_bar_below(self, hi):
        """The bar that holds the instants just below `hi`."""
        b = self.bar_of(hi)
        return b if self.start(b) < hi else b - 1

    def end(self):
        """L: the exact end of bar 1,010,000."""
        return self.start(LAST_BAR + 1)

    def low(self):
        """The start of bar -999: the lowest time."""
        return self.start(LOWEST_BAR)

    def coord(self, t):
        t = F(t)
        g = self.seg_of_time(t)
        tl = g.tl
        b = g.s + fl((t - g.T) / tl.B)
        r = t - (g.T + (b - g.s) * tl.B)
        sp = max(i for i in range(tl.n) if tl.S[i] <= r)
        return (b, sp + 1, (r - tl.S[sp]) / tl.L[sp])

    def time(self, b, sp, f):
        g = self.seg_of_bar(b)
        return g.T + (b - g.s) * g.tl.B + g.tl.S[sp - 1] + F(f) * g.tl.L[sp - 1]

    # -- the measures of section 3.4 and their inverses
    def count_of(self, c):
        b, sp, f = c
        g = self.seg_of_bar(b)
        return g.C + (b - g.s) * g.tl.n + (sp - 1) + F(f)

    def coord_of_count(self, x):
        x = F(x)
        g = self.seg_of_count(x)
        n = g.tl.n
        b = g.s + fl((x - g.C) / n)
        r = x - g.C - (b - g.s) * n
        i = fl(r)
        return (b, i + 1, r - i)

    def measure(self, unit, t):
        t = F(t)
        if unit == "frames":
            return t
        if unit == "seconds":
            return t / self.rate
        if unit == "whole-notes":
            g = self.seg_of_time(t)
            return g.Wm + (t - g.T) / g.tl.W
        if unit == "bars":
            b = self.bar_of(t)
            return (b - 1) + (t - self.start(b)) / self.bar_len(b)
        return self.count_of(self.coord(t))

    def time_of(self, unit, m):
        m = F(m)
        if unit == "frames":
            return m
        if unit == "seconds":
            return m * self.rate
        if unit == "whole-notes":
            g = self.seg_of_whole(m)
            return g.T + (m - g.Wm) * g.tl.W
        if unit == "bars":
            b = fl(m) + 1
            return self.start(b) + (m - fl(m)) * self.bar_len(b)
        return self.time(*self.coord_of_count(m))

    def per_bar_ticks(self, g, divs):
        key = (id(g), tuple(sorted(set(divs))))
        if key not in self._per_bar:
            self._per_bar[key] = sum(M.span_count_ticks(g.tl, divs, sp, F(0), F(1)) for sp in range(g.tl.n))
        return self._per_bar[key]


def class_of(unit):
    return "elapsed" if unit in ("frames", "seconds") else unit


# ----------------------------------------------------------------------------- messages
LABELS = {"points": "Points", "times": "Times", "items": "Items", "cycleLengths": "Cycle lengths",
          "changes": "Changes"}
BASE_NAMES = {"version": "Version", "operation": "Operation", "tempo": "Tempo", "tempo.value": "Tempo value",
              "tempo.note": "Tempo note", "tempo.dotted": "Tempo dotted", "meter": "Meter",
              "meter.numerator": "Meter numerator", "meter.denominator": "Meter denominator",
              "beatGrouping": "Beat grouping", "sampleRate": "Sample rate", "startBar": "Start bar",
              "barCount": "Bar count", "divisions": "Divisions", "points": "Points", "times": "Times",
              "items": "Items", "sampleRates": "Sample rates", "frameRounding": "Frame rounding",
              "window": "Window", "assign": "Assign", "cycleLength": "Cycle length",
              "cycleLengths": "Cycle lengths", "changes": "Changes", "anchor": "Anchor", "count": "Count"}


def display_name(path):
    """The human name of a request path as the contract's messages write it."""
    m = re.match(r"^(points|times|items|cycleLengths|changes)\[(\d+)\](.*)$", path)
    if m:
        words = [w for w in m.group(3).split(".") if w]
        if m.group(1) == "items" and len(words) > 1 and words[0] == "by":
            words = words[1:]
        entry = f"{LABELS[m.group(1)]}[{m.group(2)}]"
        return entry + (" " + " ".join(words) if words else "")
    head, _, tail = path.partition(".")
    if tail and head in ("window", "cycleLength", "anchor"):
        words = {"firstFrame": "first frame", "endFrameExclusive": "end frame"}
        return {"window": "Window", "cycleLength": "Cycle length", "anchor": "Anchor"}[head] + " " + " ".join(
            words.get(w, w) for w in tail.split("."))
    base, bracket, rest = path.partition("[")
    return BASE_NAMES.get(base, base) + bracket + rest


def sent_kind(value):
    if value is None:
        return "nothing"
    if isinstance(value, bool):
        return "true or false"
    if isinstance(value, (int, float)):
        return "a number"
    if isinstance(value, str):
        return "text"
    if isinstance(value, list):
        return "a list"
    return "an object"


def invalid(version, path, rule, message):
    return Refusal(error_doc(version, "invalid-field", field=path, rule=rule, message=message))


def limit_refusal(version, path, name, value, message, suggestion=None):
    return Refusal(error_doc(version, "limit-exceeded", field=path, limit=(name, value), message=message,
                             suggestion=suggestion))


def required(version, path):
    return invalid(version, path, "required", f"The request has no {path}.")


def wrong_type(version, path, expected, value):
    return invalid(version, path, "wrong-type", f"{display_name(path)} must be {expected}, not {sent_kind(value)}.")


def unknown_field(version, op, path):
    if op == "grid":
        message = f"The request has a field this version does not define: {path}."
    else:
        message = f"The request has a field the {op} operation does not define: {path}."
    return invalid(version, path, "unknown-field", message)


def bar_above_limit(version, path):
    return limit_refusal(version, path, "bar-number", LAST_BAR,
                         f"{display_name(path)} is above the limit of {LAST_BAR}.")


def positions_refusal(version, window):
    what = "This window" if window else "This request"
    suggestion = ("Use a shorter window, fewer divisions or a coarser division, or ask for the count."
                  if window else "Use a narrower range, fewer subdivision rows or a coarser division.")
    return limit_refusal(version, None, "positions", POSITIONS,
                         f"{what} would produce more than {POSITIONS} positions.", suggestion)


def entries_refusal(version):
    return limit_refusal(version, None, "unavailable-entries", ENTRIES_LIMIT,
                         f"This request would list more than {ENTRIES_LIMIT} unavailable spans.",
                         "Use fewer divisions, fewer changes or a narrower range.")


def versions_before_07(version):
    return tuple(int(x) for x in version.split(".")) < (0, 7)


# ----------------------------------------------------------------------------- the `changes` list (3.1)
NOTES = ("whole", "half", "quarter", "eighth", "sixteenth", "thirty-second")


def whole_number_member(version, node, key, path):
    """A JSON whole number: text or a non-number is a wrong type, a written fraction a `whole-number` fault."""
    value = node[key]
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise wrong_type(version, path, "a whole number", value)
    if isinstance(value, float):
        raise invalid(version, path, "whole-number",
                      f"{display_name(path)} must be written as a whole number, such as 48000.")
    return value


def check_tempo(version, op, t, path):
    if not isinstance(t, dict):
        raise wrong_type(version, path, "an object", t)
    if "value" not in t:
        raise required(version, path + ".value")
    v = t["value"]
    if not isinstance(v, str):
        raise wrong_type(version, path + ".value", "text", v)
    vp = path + ".value"
    if "/" in v:
        if not re.fullmatch(r"[0-9]+/[0-9]+", v):
            raise invalid(version, vp, "tempo-ratio-text",
                          "A ratio tempo must be written as two whole numbers separated by one slash, such as "
                          "400/3: digits only, with no sign, space or decimal point.")
        num, den = v.split("/")
        if len(num) > 12:
            raise limit_refusal(version, vp, "tempo-numerator-digits", 12,
                                "Tempo ratio has more than 12 digits before the slash.")
        if len(den) > 7:
            raise limit_refusal(version, vp, "tempo-denominator-digits", 7,
                                "Tempo ratio has more than 7 digits after the slash.")
        if int(den) == 0:
            raise invalid(version, vp, "tempo-ratio-denominator", "Tempo ratio denominator must be greater than zero.")
        positive = int(num) > 0
    else:
        if not re.fullmatch(r"[0-9]+(\.[0-9]+)?", v):
            raise invalid(version, vp, "tempo-text", "Tempo must be written as digits with an optional decimal point "
                                                     "and digits, such as 120 or 133.3.")
        whole, _, decimals = v.partition(".")
        if len(whole) > 6:
            raise limit_refusal(version, vp, "tempo-whole-digits", 6,
                                "Tempo has more than 6 digits before the decimal point.")
        if len(decimals) > 6:
            raise limit_refusal(version, vp, "tempo-decimal-digits", 6,
                                "Tempo has more than 6 digits after the decimal point.")
        positive = int(whole + decimals) > 0
    if not positive:
        raise invalid(version, vp, "greater-than-zero", "Tempo must be greater than zero.")
    if "note" not in t:
        raise required(version, path + ".note")
    if not isinstance(t["note"], str):
        raise wrong_type(version, path + ".note", "text", t["note"])
    if t["note"] not in NOTES:
        raise invalid(version, path + ".note", "allowed-value",
                      f"{display_name(path + '.note')} must be one of whole, half, quarter, eighth, sixteenth "
                      "or thirty-second.")
    if "dotted" in t and not isinstance(t["dotted"], bool):
        raise wrong_type(version, path + ".dotted", "true or false", t["dotted"])
    for key in t:
        if key not in ("value", "note", "dotted"):
            raise unknown_field(version, op, f"{path}.{key}")


def check_meter(version, op, m, path):
    if not isinstance(m, dict):
        raise wrong_type(version, path, "an object", m)
    for key in ("numerator", "denominator"):
        if key not in m:
            raise required(version, f"{path}.{key}")
    n = whole_number_member(version, m, "numerator", path + ".numerator")
    if not 1 <= n <= 32:
        raise invalid(version, path + ".numerator", "allowed-range",
                      f"{display_name(path + '.numerator')} must be from 1 to 32.")
    d = whole_number_member(version, m, "denominator", path + ".denominator")
    if d not in (1, 2, 4, 8, 16, 32):
        raise invalid(version, path + ".denominator", "allowed-value",
                      "Meter denominator must be one of 1, 2, 4, 8, 16 or 32.")
    for key in m:
        if key not in ("numerator", "denominator"):
            raise unknown_field(version, op, f"{path}.{key}")


def check_grouping(version, g, numerator, path):
    if not isinstance(g, list):
        raise wrong_type(version, path, "a list", g)
    for i, part in enumerate(g):
        if isinstance(part, bool) or not isinstance(part, int) or part < 1:
            raise invalid(version, f"{path}[{i}]", "positive-whole-number",
                          "Each beat grouping entry must be a whole number of 1 or more.")
    if sum(g) != numerator:
        raise invalid(version, path, "grouping-sum",
                      f"Beat grouping must add up to the meter numerator, {numerator}, with every part 1 or more.")


def validate_changes(version, req, op):
    """The list of entries of `changes` (empty when absent or `[]`), checked in the order of section 3.1."""
    if "changes" not in req:
        return []
    if versions_before_07(version):
        raise unknown_field(version, op, "changes")
    ch = req["changes"]
    if not isinstance(ch, list):
        raise wrong_type(version, "changes", "a list", ch)
    if len(ch) > CHANGES_LIMIT:
        raise limit_refusal(version, "changes", "changes-per-request", CHANGES_LIMIT,
                            f"The request lists more than {CHANGES_LIMIT} changes.")
    out, previous = [], None
    for i, e in enumerate(ch):
        p = f"changes[{i}]"
        if not isinstance(e, dict):
            raise wrong_type(version, p, "an object", e)
        if "at" not in e:
            raise required(version, p + ".at")
        at = e["at"]
        if not isinstance(at, dict):
            raise wrong_type(version, p + ".at", "an object", at)
        if "bar" not in at:
            raise required(version, p + ".at.bar")
        bar = whole_number_member(version, at, "bar", p + ".at.bar")
        for key in at:
            if key != "bar":
                raise unknown_field(version, op, f"{p}.at.{key}")
        if bar < 2:
            raise invalid(version, p + ".at.bar", "allowed-range",
                          f"{display_name(p + '.at.bar')} must be 2 or more: the tempo and meter of the request "
                          "hold up to the first change.")
        if bar > LAST_BAR:
            raise bar_above_limit(version, p + ".at.bar")
        if previous is not None and bar <= previous:
            raise invalid(version, p + ".at.bar", "change-order",
                          f"{display_name(p + '.at.bar')} must be greater than the bar of the change before it.")
        previous = bar
        for key in ("tempo", "meter", "beatGrouping"):
            if key not in e:
                raise required(version, f"{p}.{key}")
            if key == "tempo":
                check_tempo(version, op, e["tempo"], p + ".tempo")
            elif key == "meter":
                check_meter(version, op, e["meter"], p + ".meter")
            else:
                check_grouping(version, e["beatGrouping"], e["meter"]["numerator"], p + ".beatGrouping")
        for key in e:
            if key not in ("at", "tempo", "meter", "beatGrouping"):
                raise unknown_field(version, op, f"{p}.{key}")
        out.append(e)
    return out


def build_map(req, changes):
    tl0 = M6.timeline_of(req)
    entries = []
    for e in changes:
        t, m = e["tempo"], e["meter"]
        entries.append({"bar": e["at"]["bar"],
                        "tl": TL5(t["value"], t["note"], m["numerator"], m["denominator"], e["beatGrouping"],
                                  req["sampleRate"], dotted=t.get("dotted", False))})
    return Map(tl0, entries)


# ----------------------------------------------------------------------------- documents
def reach(mp, c, divs):
    L = mp.seg_of_bar(c[0]).tl.L[c[1] - 1]
    return [d for d in sorted(set(divs)) if d <= L and (F(c[2]) * d).denominator == 1]


def position_at(mp, t, divs=(), nearest=False):
    t = F(t)
    return M.position(mp, t, reach(mp, mp.coord(t), divs), nearest)


def fitting(doc, version, path):
    if not M5.fits(doc):
        raise M6.unrepresentable(version, path)
    return doc


def span_clip(mp, b, sp, lo, hi):
    """The part of span sp (0-based) of bar b inside [lo, hi), as fractions of the span, or None."""
    tl = mp.seg_of_bar(b).tl
    S = mp.start(b) + tl.S[sp]
    f_lo = max(F(0), (lo - S) / tl.L[sp])
    f_hi = min(F(1), (hi - S) / tl.L[sp])
    return (f_lo, f_hi) if f_lo < f_hi else None


def touched_blocks(mp, lo, hi):
    """The bars an exact interval [lo, hi) touches, as (first bar, last bar, spans or None) blocks: the two
    end bars with the spans the interval touches in them, and every span of the bars between."""
    if hi <= lo:
        return []
    bf, bl = mp.bar_of(lo), mp.last_bar_below(hi)

    def spans_of(b):
        return frozenset(sp + 1 for sp in range(mp.spans(b)) if span_clip(mp, b, sp, lo, hi))

    if bf == bl:
        return [(bf, bf, spans_of(bf))]
    blocks = [(bf, bf, spans_of(bf))]
    if bl - bf > 1:
        blocks.append((bf + 1, bl - 1, None))
    blocks.append((bl, bl, spans_of(bl)))
    return blocks


def window_ticks_map(mp, divs, lo, hi):
    out = []
    if hi <= lo:
        return out
    for b in range(mp.bar_of(lo), mp.last_bar_below(hi) + 1):
        g = mp.seg_of_bar(b)
        for sp in range(g.tl.n):
            c = span_clip(mp, b, sp, lo, hi)
            if c is not None:
                for x, r in M.span_fractions(g.tl, divs, sp, *c):
                    out.append((b, sp + 1, x, r))
    return out


def count_ticks_map(mp, divs, lo, hi):
    """Distinct ticks with exact time in [lo, hi): whole bars once per segment, the two end bars clipped."""
    if hi <= lo:
        return 0
    bf, bl = mp.bar_of(lo), mp.last_bar_below(hi)
    fa = bf if lo <= mp.start(bf) else bf + 1
    fb = bl if mp.start(bl + 1) <= hi else bl - 1
    total = 0
    if fb >= fa:
        for k, g in enumerate(mp.segs):
            s_lo, s_hi = mp.seg_range(k)
            x, y = max(fa, s_lo), min(fb, s_hi)
            if y >= x:
                total += (y - x + 1) * mp.per_bar_ticks(g, divs)
    for b in sorted({bf, bl} - set(range(fa, fb + 1))):
        g = mp.seg_of_bar(b)
        for sp in range(g.tl.n):
            c = span_clip(mp, b, sp, lo, hi)
            if c is not None:
                total += M.span_count_ticks(g.tl, divs, sp, *c)
    return total


def interval_map(mp, a, b, assign):
    a, b = F(a), F(b)
    if assign == "nearest-frame":
        a, b = a - F(1, 2), b - F(1, 2)
    return max(a, mp.low()), min(b, mp.end())


def unavailable_runs(mp, divs, blocks):
    """The runs of section 3.7: for each (division, span, step) the consecutive reported bars in which that
    division is unavailable, ordered by division, span and first bar."""
    found = {}
    for lo, hi, spans in blocks:
        for k, g in enumerate(mp.segs):
            s_lo, s_hi = mp.seg_range(k)
            x, y = max(lo, s_lo), min(hi, s_hi)
            if y < x:
                continue
            for sp in range(g.tl.n):
                if spans is not None and sp + 1 not in spans:
                    continue
                for d in sorted(set(divs)):
                    if g.tl.L[sp] < d:
                        found.setdefault((d, sp + 1), []).append((x, y, g.tl.L[sp] / d))
    out = []
    for (d, sp) in sorted(found):
        merged = []
        for x, y, step in sorted(found[(d, sp)], key=lambda e: e[0]):
            if merged and merged[-1][1] + 1 == x and merged[-1][2] == step:
                merged[-1][1] = y
            else:
                merged.append([x, y, step])
        for x, y, step in merged:
            out.append({"division": d, "span": sp, "firstBar": x, "lastBar": y,
                        "reason": "step-shorter-than-one-frame", "framesPerStep": fr(step)})
    return out


def point_blocks(bars):
    return [(b, b, None) for b in sorted(set(bars))]


def legacy_unavailable(mp, divs, blocks=None):
    """The 0.6 list of a request without `changes`: every span, or the spans the interval touches."""
    tl = mp.segs[0].tl
    if blocks is None:
        return M.unavailable(tl, divs)
    spans = set()
    for _lo, _hi, s in blocks:
        spans |= set(range(1, tl.n + 1)) if s is None else set(s)
    return [e for e in M.unavailable(tl, divs) if e["span"] in spans]


def unavailable_list(mp, divs, blocks, has_changes, point_op, version):
    if not has_changes:
        entries = legacy_unavailable(mp, divs, None if point_op else blocks)
    else:
        entries = unavailable_runs(mp, divs, blocks)
    if len(entries) > ENTRIES_LIMIT:
        raise entries_refusal(version)
    return entries


# ----------------------------------------------------------------------------- items
def coordinate_item(version, mp, node, path):
    """A coordinate of a request -> (bar, span, fraction): the bar against the floor and the last bar, the
    span against the span count of that bar's segment."""
    bar = node["bar"]
    if bar < LOWEST_BAR:
        raise M6.pre_roll(version, f"{path}.bar")
    if bar > LAST_BAR:
        raise bar_above_limit(version, f"{path}.bar")
    n = mp.spans(bar)
    if not 1 <= node["span"] <= n:
        raise invalid(version, f"{path}.span", "allowed-range", f"{display_name(path + '.span')} must be from 1 to {n}.")
    num = M6.unsigned(version, node["fraction"]["numerator"], f"{path}.fraction.numerator")
    den = M6.unsigned(version, node["fraction"]["denominator"], f"{path}.fraction.denominator")
    return bar, node["span"], F(num, den)


def instant_item(version, mp, node, path):
    """An instant -> (time, coordinate); a coordinate is checked against its bar, a frame or seconds against
    the lowest time and the end of the timeline."""
    if "coordinate" in node:
        c = coordinate_item(version, mp, node["coordinate"], path + ".coordinate")
        return mp.time(*c), c
    if "frame" in node:
        t = F(M6.signed(version, node["frame"], path + ".frame")) + M6.remainder_of(
            version, node.get("remainder"), path + ".remainder")
    else:
        s = node["seconds"]
        t = F(M6.signed(version, s["numerator"], path + ".seconds.numerator"),
              M6.unsigned(version, s["denominator"], path + ".seconds.denominator")) * mp.rate
    if t < mp.low():
        raise M6.pre_roll(version, path)
    if t >= mp.end():
        raise limit_refusal(version, path, "bar-number", LAST_BAR, f"{display_name(path)} is in a bar above {LAST_BAR}.")
    return t, mp.coord(t)


def amount_of(version, node, path):
    return F(M6.signed(version, node["numerator"], path + ".numerator"),
             M6.unsigned(version, node["denominator"], path + ".denominator"))


def target_checks(version, mp, t, path, rule):
    """The floor and the last bar of a derived time; `rule` names the wording ('offset' or 'cycle')."""
    if t < mp.low():
        raise M6.pre_roll(version, path)
    if t >= mp.end():
        text = (f"{display_name(path.split('.')[0])} offset lands in a bar above {LAST_BAR}." if rule == "offset"
                else f"{display_name(path)} lands in a bar above {LAST_BAR}.")
        raise limit_refusal(version, path, "bar-number", LAST_BAR, text)


# ----------------------------------------------------------------------------- the operations
def run(req, version, op, mp, has_changes):
    divs = [int(d) for d in req.get("divisions", [])]
    nearest = req.get("frameRounding") == "nearest"
    return {"grid": run_grid, "resolve": run_resolve, "reexpress": run_reexpress, "locate": run_locate,
            "offset": run_offset, "window": run_window, "count": run_window, "phase": run_phase,
            "unphase": run_unphase, "coincidence": run_coincidence}[op](req, version, op, mp, divs, nearest,
                                                                       has_changes)


def run_grid(req, version, op, mp, divs, nearest, has_changes):
    start, count = req["startBar"], req["barCount"]
    if start < LOWEST_BAR:
        raise M6.pre_roll(version, "startBar")
    lo, hi = mp.start(start), mp.start(start + count)
    if count_ticks_map(mp, divs, lo, hi) > POSITIONS:
        raise positions_refusal(version, False)
    first, end = ce(lo), ce(hi)
    bars, positions = [], []
    for b in range(start, start + count):
        g = mp.seg_of_bar(b)
        origin = mp.start(b)
        bars.append({"bar": b, "start": M5.boundary(origin, nearest), "end": M5.boundary(mp.start(b + 1), nearest),
                     "beatSpans": [{"span": i + 1, "start": M5.boundary(origin + g.tl.S[i], nearest),
                                    "end": M5.boundary(origin + g.tl.S[i] + g.tl.L[i], nearest)}
                                   for i in range(g.tl.n)]})
        for sp in range(g.tl.n):
            for x, _ in M.span_fractions(g.tl, divs, sp, F(0), F(1)):
                positions.append(fitting(position_at(mp, mp.time(b, sp + 1, x), divs, nearest), version, "range"))
    entries = unavailable_list(mp, divs, [(start, start + count - 1, None)], has_changes, False, version)
    return {"kind": "grid-result", "version": version,
            "range": {"startBar": start, "barCount": count, "firstFrame": str(first), "endFrameExclusive": str(end),
                      "frameCount": str(end - first)},
            "bars": bars, "positions": positions, "unavailableSpans": entries}


def run_resolve(req, version, op, mp, divs, nearest, has_changes):
    points, bars = [], []
    for i, node in enumerate(req["points"]):
        c = coordinate_item(version, mp, node, f"points[{i}]")
        points.append(fitting(position_at(mp, mp.time(*c), divs, nearest), version, f"points[{i}]"))
        bars.append(c[0])
    entries = unavailable_list(mp, divs, point_blocks(bars), has_changes, True, version)
    return {"kind": "resolve-result", "version": version, "points": points, "unavailableSpans": entries}


def run_reexpress(req, version, op, mp, divs, nearest, has_changes):
    points = []
    for i, node in enumerate(req["points"]):
        t, _ = instant_item(version, mp, node, f"points[{i}]")
        seconds = t / mp.rate
        at_rates = []
        for rate in req["sampleRates"]:
            at = seconds * rate
            f = fl(at)
            entry = {"sampleRate": rate, "time": {"frame": str(f), "remainder": fr(at - f)},
                     "frames": [str(f)] if at == f else [str(f), str(f + 1)]}
            if nearest:
                entry["nearestFrame"] = str(fl(at + F(1, 2)))
            at_rates.append(entry)
        points.append({"elapsedSeconds": fr(seconds), "atRates": at_rates})
    return {"kind": "reexpress-result", "version": version, "points": points}


def nearest_tick(mp, divs, t):
    """The tick nearest to t among the available requested divisions of the bars around it (the later one on
    an exact tie), or None when no division is available anywhere."""
    if not any(d <= L for g in mp.segs for L in g.tl.L for d in set(divs)):
        return None
    b = mp.bar_of(t)
    best = None
    for bar in range(max(b - 1, LOWEST_BAR), b + 2):
        g = mp.seg_of_bar(bar)
        for sp in range(g.tl.n):
            for d in sorted(set(divs)):
                if d <= g.tl.L[sp]:
                    for j in range(d):
                        tt = mp.time(bar, sp + 1, F(j, d))
                        key = (abs(tt - t), -tt)
                        if best is None or key < best[0]:
                            best = (key, tt)
    assert best is not None, "the nearest tick is not within the bars around the time: widen the search"
    return best[1]


def run_locate(req, version, op, mp, divs, nearest, has_changes):
    located, bars = [], []
    for i, node in enumerate(req["times"]):
        t, c = instant_item(version, mp, node, f"times[{i}]")
        entry = {"point": fitting(position_at(mp, t, divs, nearest), version, f"times[{i}]")}
        bars.append(c[0])
        tick = nearest_tick(mp, divs, t)
        if tick is not None:
            if tick >= mp.end():
                raise limit_refusal(version, f"times[{i}]", "bar-number", LAST_BAR,
                                    f"The nearest tick of times[{i}] is in a bar above {LAST_BAR}.")
            entry["nearestTick"] = fitting(position_at(mp, tick, divs, nearest), version, f"times[{i}]")
            entry["residual"] = fr(t - tick)
            bars.append(mp.coord(tick)[0])
        located.append(entry)
    entries = unavailable_list(mp, divs, point_blocks(bars), has_changes, True, version)
    return {"kind": "locate-result", "version": version, "located": located, "unavailableSpans": entries}


def run_offset(req, version, op, mp, divs, nearest, has_changes):
    points, bars = [], []
    for i, it in enumerate(req["items"]):
        origin = coordinate_item(version, mp, it["from"], f"items[{i}].from")
        amount = amount_of(version, it["by"]["amount"], f"items[{i}].by.amount")
        unit = it["by"]["unit"]
        t = mp.time_of(unit, mp.measure(unit, mp.time(*origin)) + amount)
        target_checks(version, mp, t, f"items[{i}].by", "offset")
        points.append(fitting(position_at(mp, t, divs, nearest), version, f"items[{i}]"))
        bars.append(mp.coord(t)[0])
    entries = unavailable_list(mp, divs, point_blocks(bars), has_changes, True, version)
    return {"kind": "offset-result", "version": version, "points": points, "unavailableSpans": entries}


def run_window(req, version, op, mp, divs, nearest, has_changes):
    w = req["window"]
    a = M6.signed(version, w["firstFrame"], "window.firstFrame")
    b = M6.signed(version, w["endFrameExclusive"], "window.endFrameExclusive")
    assign = req.get("assign", "time")
    if b < a:
        raise invalid(version, "window.endFrameExclusive", "allowed-range",
                      "Window end frame must be at or after the first frame.")
    low = mp.low()
    if a < (fl(low) if assign == "time" else fl(low + F(1, 2))):
        raise M6.pre_roll(version, "window.firstFrame")
    L = mp.end()
    if b > (ce(L) if assign == "time" else ce(L + F(1, 2))):
        raise limit_refusal(version, "window.endFrameExclusive", "bar-number", LAST_BAR,
                            f"Window end frame is past the end of bar {LAST_BAR}.")
    lo, hi = interval_map(mp, a, b, assign)
    window = {"firstFrame": str(a), "endFrameExclusive": str(b), "frameCount": str(b - a)}
    if op == "count":
        n = count_ticks_map(mp, divs, lo, hi)
        entries = unavailable_list(mp, divs, touched_blocks(mp, lo, hi), has_changes, False, version)
        return {"kind": "count-result", "version": version, "window": window, "count": str(n),
                "unavailableSpans": entries}
    if count_ticks_map(mp, divs, lo, hi) > POSITIONS:
        raise positions_refusal(version, True)
    rounding = nearest or assign == "nearest-frame"
    positions = [fitting(position_at(mp, mp.time(bb, s, x), divs, rounding), version, "window")
                 for (bb, s, x, _r) in window_ticks_map(mp, divs, lo, hi)]
    entries = unavailable_list(mp, divs, touched_blocks(mp, lo, hi), has_changes, False, version)
    return {"kind": "window-result", "version": version, "window": window, "positions": positions,
            "unavailableSpans": entries}


def cycle_of(version, node, path):
    return amount_of_positive(version, node["amount"], path + ".amount"), node["unit"]


def amount_of_positive(version, node, path):
    return F(M6.unsigned(version, node["numerator"], path + ".numerator"),
             M6.unsigned(version, node["denominator"], path + ".denominator"))


def cycle_measure_amount(mp, amount, unit):
    """The cycle length in the unit's measure: frames for the elapsed class (seconds times the rate)."""
    return amount * mp.rate if unit == "seconds" else amount


def anchor_of(version, req, mp):
    if "anchor" not in req:
        return mp.time(1, 1, 0)
    return instant_item(version, mp, req["anchor"], "anchor")[0]


def cycle_summary(mp, amount, unit, has_changes):
    """cycleFrames, loopCycles and loopFrames of a cycle: only for an elapsed cycle once there are changes,
    otherwise as 0.6."""
    if not has_changes:
        return M.pdoc_cycle(mp.segs[0].tl, amount, unit)
    if unit not in ("frames", "seconds"):
        return {}
    c = cycle_measure_amount(mp, amount, unit)
    return {"cycleFrames": fr(c), "loopCycles": str(c.denominator), "loopFrames": str(c.numerator)}


def run_phase(req, version, op, mp, divs, nearest, has_changes):
    amount, unit = cycle_of(version, req["cycleLength"], "cycleLength")
    ta = anchor_of(version, req, mp)
    step = cycle_measure_amount(mp, amount, unit)
    mode = unit if unit in ("whole-notes", "bars", "spans") else "frames"
    points = []
    for i, node in enumerate(req["points"]):
        t, c = instant_item(version, mp, node, f"points[{i}]")
        x = (mp.measure(mode, t) - mp.measure(mode, ta)) / step
        cyc = fl(x)
        points.append({"coordinate": coord_doc(c), "cycle": str(cyc), "phase": fr(x - cyc)})
    return {"kind": "phase-result", "version": version, **cycle_summary(mp, amount, unit, has_changes),
            "points": points}


def run_unphase(req, version, op, mp, divs, nearest, has_changes):
    amount, unit = cycle_of(version, req["cycleLength"], "cycleLength")
    ta = anchor_of(version, req, mp)
    step = cycle_measure_amount(mp, amount, unit)
    mode = unit if unit in ("whole-notes", "bars", "spans") else "frames"
    points, bars = [], []
    for i, it in enumerate(req["items"]):
        cyc = M6.signed(version, it["cycle"], f"items[{i}].cycle")
        ph = F(M6.unsigned(version, it["phase"]["numerator"], f"items[{i}].phase.numerator"),
               M6.unsigned(version, it["phase"]["denominator"], f"items[{i}].phase.denominator"))
        t = mp.time_of(mode, mp.measure(mode, ta) + (F(cyc) + ph) * step)
        target_checks(version, mp, t, f"items[{i}].cycle", "cycle")
        points.append(fitting(position_at(mp, t, divs, nearest), version, f"items[{i}]"))
        bars.append(mp.coord(t)[0])
    entries = unavailable_list(mp, divs, point_blocks(bars), has_changes, True, version)
    return {"kind": "unphase-result", "version": version, **cycle_summary(mp, amount, unit, has_changes),
            "points": points, "unavailableSpans": entries}


def frac_lcm(values):
    p = values[0]
    for v in values[1:]:
        p = F(p.numerator * v.numerator // gcd(p.numerator, v.numerator), gcd(p.denominator, v.denominator))
    return p


def run_coincidence(req, version, op, mp, divs, nearest, has_changes):
    cycles = [cycle_of(version, c, f"cycleLengths[{i}]") for i, c in enumerate(req["cycleLengths"])]
    count = int(req.get("count", 3))
    ta = anchor_of(version, req, mp)
    if not has_changes:
        return M6.v6(M.coincidence_doc(mp.segs[0].tl, cycles, ("coord", mp.coord(ta)), count, divs, nearest),
                     version)
    first = class_of(cycles[0][1])
    for j, (_a, unit) in enumerate(cycles):
        if class_of(unit) != first:
            raise invalid(version, f"cycleLengths[{j}].unit", "unit-mix",
                          "Cycle lengths must be in one kind of unit when changes are present: all elapsed "
                          "(frames and seconds), all whole-notes, all bars or all spans.")
    period = frac_lcm([cycle_measure_amount(mp, a, u) for a, u in cycles])
    mode = {"elapsed": "frames"}.get(first, first)
    doc = {"kind": "coincidence-result", "version": version}
    if first == "elapsed":
        doc["periodFrames"], doc["periodSeconds"] = fr(period), fr(period / mp.rate)
    elif first == "spans":
        doc["periodSpans"] = fr(period)
    elif first == "bars":
        doc["periodBars"] = fr(period)
    else:
        doc["periodWholeNotes"] = fr(period)
    m0 = mp.measure(mode, ta)
    points, bars = [], [mp.coord(ta)[0]]
    for k in range(count):
        t = mp.time_of(mode, m0 + k * period)
        if t >= mp.end():
            raise limit_refusal(version, "count", "bar-number", LAST_BAR,
                                f"Count reaches a point in a bar above {LAST_BAR}.")
        points.append(fitting(position_at(mp, t, divs, nearest), version, "points"))
        bars.append(mp.coord(t)[0])
    doc["points"] = points
    doc["unavailableSpans"] = unavailable_list(mp, divs, point_blocks(bars), True, True, version)
    return doc


# ----------------------------------------------------------------------------- the answer
def answer(req):
    """The answer document of a request that names 0.6 or 0.7. A request with no effective `changes` is
    answered by the 0.6 model with its own version; one with `changes` is validated (3.1) and run through
    the map. Refusals are returned as error documents."""
    version = req["version"]
    op = req.get("operation", "grid")
    try:
        changes = validate_changes(version, req, op)
        if not changes:
            return M6.answer(req)
        return run(req, version, op, build_map(req, changes), True)
    except Refusal as refusal:
        return refusal.doc


def answer_map(req, forced=False):
    """`answer`, except that with `forced` a request with no `changes` also goes through the map code (one
    segment), with the 0.6 meaning of the three metadata families."""
    version = req["version"]
    op = req.get("operation", "grid")
    try:
        changes = validate_changes(version, req, op)
        if changes or forced:
            return run(req, version, op, build_map(req, changes), bool(changes))
        return M6.answer(req)
    except Refusal as refusal:
        return refusal.doc


# ----------------------------------------------------------------------------- the gates
def gate(root):
    """The first gate: the model's answers to the first 200 recorded requests of the 0.6 baseline equal the
    recorded results byte for byte (length and SHA-256), both through `answer` and through the map code with
    one segment. Returns (checked, differences)."""
    import hashlib
    import json
    requests = [json.loads(line) for line in
                (root / "fixtures/compat/generated-0-6.jsonl").read_text().splitlines()][:200]
    rows = [line.split("\t") for line in (root / "fixtures/compat/outcomes-0-6.tsv").read_text().splitlines()
            if line.startswith("gen/")]
    assert len(requests) == len(rows) == 200
    diffs = []
    for req, row in zip(requests, rows):
        for name, doc in (("answer", answer(req)), ("map", answer_map(req, forced=True))):
            data = M.compact(doc).encode("utf-8")
            if not (doc["kind"] == row[1] and len(data) == int(row[2]) and hashlib.sha256(data).hexdigest() == row[3]):
                diffs.append((row[0], name))
    return len(rows), diffs


def gate_section_2():
    """Every number of section 2 of the proposal, re-derived by the model."""
    t1 = TL5("140", "quarter", 4, 4, [2, 2], 48000)
    t2 = TL5("90", "quarter", 7, 8, [3, 2, 2], 48000)
    mp = Map(t1, [{"bar": 3, "tl": t2}])
    g1, g2 = mp.segs
    checks = [
        ("quarter, group, bar of segment 1", (t1.W / 4, t1.L[0], t1.B), (F(144000, 7), F(288000, 7), F(576000, 7))),
        ("the join", (mp.start(3), fl(mp.start(3)), mp.start(3) - fl(mp.start(3))),
         (F(1152000, 7), 164571, F(3, 7))),
        ("segment 2: quarter, eighth, groups, bar", (t2.W / 4, t2.W / 8, t2.L, t2.B),
         (F(32000), F(16000), [F(48000), F(32000), F(32000)], F(112000))),
        ("bar 4 and bar 5 start", (mp.start(4), mp.start(5)), (F(1936000, 7), F(2720000, 7))),
        ("bar 0 starts", (mp.start(0), fl(mp.start(0)), mp.start(0) - fl(mp.start(0))), (F(-576000, 7), -82286, F(2, 7))),
        ("resolve bar 3 span 2 1/2", mp.time(3, 2, F(1, 2)), F(1600000, 7)),
        ("locate frame 164571", mp.coord(F(164571)), (2, 2, F(95999, 96000))),
        ("locate frame 164572", mp.coord(F(164572)), (3, 1, F(1, 84000))),
    ]
    origin = mp.time(2, 1, F(1, 2))
    checks.append(("offset +1 bars", (mp.coord(mp.time_of("bars", mp.measure("bars", origin) + 1)),
                                      mp.time_of("bars", mp.measure("bars", origin) + 1) - origin),
                   ((3, 1, F(7, 12)), F(628000, 7))))
    o2 = mp.time(2, 2, F(1, 2))
    checks.append(("offset +2 spans", (mp.count_of((2, 2, F(1, 2))), mp.coord(mp.time_of("spans", mp.measure("spans", o2) + 2))),
                   (F(7, 2), (3, 2, F(1, 2)))))
    t3 = mp.time_of("whole-notes", mp.measure("whole-notes", o2) + 1)
    checks.append(("offset +1 whole-notes", (o2, mp.coord(t3), t3, (g2.T - o2) / g1.tl.W, g2.tl.W),
                   (F(144000), (3, 3, F(1, 2)), F(1824000, 7), F(1, 4), F(128000))))
    ta = mp.time(4, 1, 0)
    x = (mp.measure("bars", ta) - mp.measure("bars", mp.time(1, 1, 0))) / 2
    back = mp.time_of("bars", mp.measure("bars", mp.time(1, 1, 0)) + (1 + F(1, 2)) * 2)
    checks.append(("phase in 2 bars, and unphase back", (fl(x), x - fl(x), mp.coord(back)), (1, F(1, 2), (4, 1, F(0)))))
    wrong = (ta - 0) / (2 * t1.B)
    checks.append(("elapsed reading would say 49/72", wrong - fl(wrong), F(49, 72)))
    period = frac_lcm([F(3), F(4)])
    bar13 = mp.time_of("bars", F(0) + period)
    checks.append(("coincidence of 3 and 4 bars", (period, mp.coord(bar13)[0], bar13, fl(bar13), bar13 - fl(bar13)),
                   (F(12), 13, F(8992000, 7), 1284571, F(3, 7))))
    for name, got, want in checks:
        assert got == want, (name, got, want)
    # the window and count rows
    lo, hi = F(140000), F(190000)
    ticks = [(b, s, x) for b, s, x, _ in window_ticks_map(mp, [2], lo, hi)]
    assert ticks == [(2, 2, F(1, 2)), (3, 1, F(0)), (3, 1, F(1, 2))], ticks
    assert [fl(mp.time(*t)) for t in ticks] == [144000, 164571, 188571]
    for assign in ("time", "nearest-frame"):
        a = [(b, s, x) for b, s, x, _ in window_ticks_map(mp, [2], *interval_map(mp, 140000, 165000, assign))]
        b_ = [(b, s, x) for b, s, x, _ in window_ticks_map(mp, [2], *interval_map(mp, 165000, 190000, assign))]
        assert a + b_ == ticks and a == ticks[:2] and b_ == ticks[2:], (assign, a, b_)
    lo, hi = interval_map(mp, 0, 388572, "time")
    assert count_ticks_map(mp, [40000], lo, hi) == 240001
    assert count_ticks_map(mp, [40000], lo, hi) > POSITIONS
    runs = unavailable_runs(mp, [40000], touched_blocks(mp, lo, hi))
    assert runs == [{"division": 40000, "span": s, "firstBar": 3, "lastBar": 4,
                     "reason": "step-shorter-than-one-frame", "framesPerStep": fr(F(4, 5))} for s in (2, 3)], runs
    assert F(1) < t1.L[0] / 40000 < F(103, 100) and g2.tl.L[1] / 40000 == F(4, 5)
    return len(checks) + 8


def main():
    from pathlib import Path
    root = Path(__file__).resolve().parents[2]
    checked, diffs = gate(root)
    print(f"gate 1: {checked} recorded 0.6 results, {len(diffs)} differences", diffs)
    print("gate 2: section 2 of the proposal,", gate_section_2(), "checks")
    return 0 if not diffs else 1


if __name__ == "__main__":
    sys.exit(main())
