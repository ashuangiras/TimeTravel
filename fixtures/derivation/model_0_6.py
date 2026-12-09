"""Independent exact-fraction model of the TimeTravel 0.6 contract (pre-roll and signed positions).

Contract 0.6 lets a position lie before bar 1 beat 1 (frame 0): bar 0 and the bars below it, down to bar
-999 (1,000 bars of pre-roll), negative frames and negative seconds. Bar b starts at (b - 1) x B frames,
so bar 1 is still at frame 0 and every earlier answer is unchanged. This file adds to `model.py` and
`model_0_5.py` (neither is edited) the signed variants of what they derive, and `answer(request)`, which
reads a request document of any of the ten operations the way the contract's steps read it and returns
the answer document, with Python `Fraction` only: no floats, no engine code and no Rust reference model.
`generate_fixtures_0_6.py` derives every fixture of `fixtures/contract-0.6/` from it.

Standard library only. Nothing here reads or writes a file or starts a process.
"""
import re
from fractions import Fraction as F

import model as M
from model import (BAR_LIMIT, D127, ce, fl, fr, coord_doc, instant_time, phase_doc, position,
                   unavailable, unit_frames, window_ticks, count_ticks, clip, coincidence_doc,
                   pdoc_cycle, phase_of, divisors)
from model_0_5 import TL5, grid_doc, resolve_doc

PRE_ROLL = 1000                 # bars before bar 1 a position may lie in: bars 0 to -999
LOWEST_BAR = 1 - PRE_ROLL       # -999
START_BAR_LIMIT = 1_000_000
POSITIONS = 200_000


def low(tl):
    """The start of the lowest bar: -1,000 x B frames, the lowest time."""
    return -PRE_ROLL * tl.B


def lowest_start(tl, assign):
    """The lowest first frame of a window: floor(low) for `time`, floor(low + 1/2) for `nearest-frame`."""
    return fl(low(tl)) if assign == "time" else fl(low(tl) + F(1, 2))


def v6(doc, version="0.6"):
    doc = dict(doc)
    doc["version"] = version
    return doc


# ----------------------------------------------------------------------------- errors
class Refusal(Exception):
    """An error document of the contract, built by `error_doc`."""

    def __init__(s, doc):
        super().__init__(doc["code"], doc.get("field"))
        s.doc = doc


def error_doc(version, code, field=None, rule=None, limit=None, message="", suggestion=None):
    d = {"kind": "error", "version": version, "code": code}
    if field is not None:
        d["field"] = field
    if rule is not None:
        d["rule"] = rule
    if limit is not None:
        d["limit"] = {"name": limit[0], "value": str(limit[1])}
    d["message"] = message
    if suggestion is not None:
        d["suggestion"] = suggestion
    return d


def name_of(path):
    """The human name of a request path, as the contract's messages write it (a small subset: the paths
    the position rules name)."""
    m = re.match(r"^(points|times|items)\[(\d+)\](.*)$", path)
    if m:
        label = {"points": "Points", "times": "Times", "items": "Items"}[m.group(1)]
        words = [w for w in m.group(3).split(".") if w]
        if m.group(1) == "items" and len(words) > 1 and words[0] == "by":
            words = words[1:]
        entry = f"{label}[{m.group(2)}]"
        return entry + (" " + " ".join(words) if words else "")
    head, _, tail = path.partition(".")
    if tail and head in ("window", "anchor"):
        words = {"firstFrame": "first frame", "endFrameExclusive": "end frame"}
        return {"window": "Window", "anchor": "Anchor"}[head] + " " + " ".join(
            words.get(w, w) for w in tail.split("."))
    return {"startBar": "Start bar", "anchor": "Anchor"}.get(path, path)


def pre_roll(version, path):
    return Refusal(error_doc(version, "limit-exceeded", field=path, limit=("pre-roll-bars", PRE_ROLL),
                             message=f"{name_of(path)} is more than {PRE_ROLL} bars before bar 1."))


def decimal_text(version, path):
    return Refusal(error_doc(
        version, "invalid-field", field=path, rule="decimal-text",
        message=f"{name_of(path)} must be written as digits with an optional minus sign, no leading zeros, "
                "such as 3, 0 or -3."))


def unrepresentable(version, path):
    return Refusal(error_doc(version, "unrepresentable-value", field=path, rule="exact-value-bound",
                             limit=("exact-integer-magnitude", D127),
                             message="A required exact value is too large to represent."))


SIGNED = re.compile(r"^(0|-?[1-9][0-9]*)$")


def signed(version, text, path):
    """A signed whole number written as canonical text (`-0`, `+1` and a leading zero are refused)."""
    if not isinstance(text, str) or not SIGNED.match(text):
        raise decimal_text(version, path)
    value = int(text)
    if abs(value) > D127:
        raise unrepresentable(version, path)
    return value


def unsigned(version, text, path):
    """A part of a fraction (a remainder, a numerator or a denominator): digits only."""
    if not isinstance(text, str) or not re.match(r"^(0|[1-9][0-9]*)$", text):
        raise Refusal(error_doc(
            version, "invalid-field", field=path, rule="decimal-text",
            message=f"{name_of(path)} must be written as digits with no sign and no leading zeros, "
                    "such as 3 or 0."))
    return int(text)


# ----------------------------------------------------------------------------- windows
def interval6(tl, a, b, assign):
    """The exact-time interval [lo, hi) of the whole-frame window [a, b), cut to [low, L)."""
    a, b = F(a), F(b)
    if assign == "nearest-frame":
        a, b = a - F(1, 2), b - F(1, 2)
    return max(a, low(tl)), min(b, tl.end_of_last_bar())


def touched6(tl, lo, hi):
    if hi <= lo:
        return set()
    if hi - lo >= tl.B:
        return set(range(1, tl.n + 1))
    out = set()
    for b in range(fl(lo / tl.B) + 1, ce(hi / tl.B) + 1):
        for sp in range(tl.n):
            if clip(tl, b, sp, lo, hi) is not None:
                out.add(sp + 1)
    return out


def window_doc6(tl, divs, a, b, assign="time", rounding=False):
    lo, hi = interval6(tl, a, b, assign)
    nearest = rounding or assign == "nearest-frame"
    pos = [position(tl, tl.time(b_, s, x), r, nearest) for (b_, s, x, r) in window_ticks(tl, divs, lo, hi)]
    spans = touched6(tl, lo, hi)
    return {"kind": "window-result", "version": "0.6",
            "window": {"firstFrame": str(a), "endFrameExclusive": str(b), "frameCount": str(b - a)},
            "positions": pos, "unavailableSpans": [e for e in unavailable(tl, divs) if e["span"] in spans]}


def count_doc6(tl, divs, a, b, assign="time"):
    lo, hi = interval6(tl, a, b, assign)
    spans = touched6(tl, lo, hi)
    return {"kind": "count-result", "version": "0.6",
            "window": {"firstFrame": str(a), "endFrameExclusive": str(b), "frameCount": str(b - a)},
            "count": str(count_ticks(tl, divs, lo, hi)),
            "unavailableSpans": [e for e in unavailable(tl, divs) if e["span"] in spans]}


# ----------------------------------------------------------------------------- reexpress, locate, offset
def reexpress_doc6(tl, instants, rates, nearest=False, version="0.6"):
    points = []
    for inst in instants:
        t, _ = instant_time(tl, inst)
        seconds = t / tl.rate
        at_rates = []
        for rate in rates:
            at = seconds * rate
            f = fl(at)
            entry = {"sampleRate": rate, "time": {"frame": str(f), "remainder": fr(at - f)},
                     "frames": [str(f)] if at == f else [str(f), str(f + 1)]}
            if nearest:
                entry["nearestFrame"] = str(fl(at + F(1, 2)))
            at_rates.append(entry)
        points.append({"elapsedSeconds": fr(seconds), "atRates": at_rates})
    return {"kind": "reexpress-result", "version": version, "points": points}


def reach_of(tl, c, divs):
    avail = [d for d in sorted(set(divs)) if d <= tl.L[c[1] - 1]]
    return [d for d in avail if (F(c[2]) * d).denominator == 1]


def point_at(tl, t, divs=(), nearest=False):
    return position(tl, t, reach_of(tl, tl.coord(F(t)), divs), nearest)


def nearest_tick(tl, divs, t):
    """The tick nearest to the time t among the available requested divisions of every span, the later
    one on an exact tie, or None when no division is available anywhere. Brute force over the bars around t
    (the lowest bar is -999)."""
    if not any(d <= tl.L[sp] for sp in range(tl.n) for d in set(divs)):
        return None
    b = tl.coord(t)[0]
    best = None
    for bar in range(max(b - 1, LOWEST_BAR), b + 2):
        for sp in range(tl.n):
            for d in sorted(set(divs)):
                if d > tl.L[sp]:
                    continue
                for j in range(d):
                    tt = tl.time(bar, sp + 1, F(j, d))
                    key = (abs(tt - t), -tt)
                    if best is None or key < best[0]:
                        best = (key, tt)
    return best[1]


def locate_doc6(tl, instants, divs=(), nearest=False, version="0.6"):
    located = []
    for inst in instants:
        t, _ = instant_time(tl, inst)
        entry = {"point": point_at(tl, t, divs, nearest)}
        tick = nearest_tick(tl, divs, t)
        if tick is not None:
            entry["nearestTick"] = point_at(tl, tick, divs, nearest)
            entry["residual"] = fr(t - tick)
        located.append(entry)
    return {"kind": "locate-result", "version": version, "located": located,
            "unavailableSpans": unavailable(tl, divs)}


def offset_target(tl, origin, amount, unit):
    """The exact time an offset reaches: a time unit adds amount x the unit's frames, `spans` moves the
    span count of the origin by `amount`, keeping the fraction."""
    if unit == "spans":
        c = tl.coord_of_count(tl.count_of(origin) + F(amount))
        return tl.time(*c)
    return tl.time(*origin) + F(amount) * unit_frames(tl, unit)


def offset_doc6(tl, items, divs=(), nearest=False, version="0.6"):
    points = []
    for i, (origin, amount, unit) in enumerate(items):
        t = offset_target(tl, origin, amount, unit)
        if tl.coord(t)[0] < LOWEST_BAR:
            raise pre_roll(version, f"items[{i}].by")
        points.append(point_at(tl, t, divs, nearest))
    return {"kind": "offset-result", "version": version, "points": points,
            "unavailableSpans": unavailable(tl, divs)}


# ----------------------------------------------------------------------------- cycles
def unphase_of6(tl, amount, unit, anchor, cyc, ph):
    """(exact time, coordinate) of cycle `cyc` at phase `ph`; the lowest bar is -999."""
    ta, ca = instant_time(tl, anchor)
    x = F(cyc) + F(ph)
    if unit == "spans":
        c = tl.coord_of_count(tl.count_of(ca) + x * F(amount))
        t = tl.time(*c)
    else:
        t = ta + x * F(amount) * unit_frames(tl, unit)
        c = tl.coord(t)
    return t, c


def unphase_doc6(tl, amount, unit, anchor, items, divs=(), nearest=False, version="0.6"):
    pts = []
    for i, (cyc, ph) in enumerate(items):
        t, c = unphase_of6(tl, amount, unit, anchor, cyc, ph)
        if c[0] < LOWEST_BAR:
            raise pre_roll(version, f"items[{i}].cycle")
        avail = [d for d in sorted(set(divs)) if d <= tl.L[c[1] - 1]]
        pts.append(position(tl, t, [d for d in avail if (F(c[2]) * d).denominator == 1], nearest))
    return {"kind": "unphase-result", "version": version, **pdoc_cycle(tl, amount, unit),
            "points": pts, "unavailableSpans": unavailable(tl, divs)}


# ----------------------------------------------------------------------------- reading a request
def coordinate(version, node, path):
    """A coordinate document -> (bar, span, fraction); the bar is checked against the floor."""
    bar = node["bar"]
    if bar < LOWEST_BAR:
        raise pre_roll(version, f"{path}.bar")
    fraction = node["fraction"]
    num = unsigned(version, fraction["numerator"], f"{path}.fraction.numerator")
    den = unsigned(version, fraction["denominator"], f"{path}.fraction.denominator")
    return bar, node["span"], F(num, den)


def remainder_of(version, node, path):
    if node is None:
        return F(0)
    return F(unsigned(version, node["numerator"], f"{path}.numerator"),
             unsigned(version, node["denominator"], f"{path}.denominator"))


def instant(version, node, path):
    """An instant document -> a `model.py` instant tuple, its text checked for spelling."""
    if "coordinate" in node:
        return ("coord", coordinate(version, node["coordinate"], f"{path}.coordinate"))
    if "frame" in node:
        frame = signed(version, node["frame"], f"{path}.frame")
        return ("frame", frame, remainder_of(version, node.get("remainder"), f"{path}.remainder"))
    seconds = node["seconds"]
    num = signed(version, seconds["numerator"], f"{path}.seconds.numerator")
    den = unsigned(version, seconds["denominator"], f"{path}.seconds.denominator")
    return ("seconds", F(num, den))


def check_floor(version, tl, inst, path):
    """An instant given as a frame or as seconds below the start of bar -999 is refused at its path."""
    if inst[0] != "coord" and instant_time(tl, inst)[0] < low(tl):
        raise pre_roll(version, path)


def timeline_of(req):
    t = req["tempo"]
    m = req["meter"]
    return TL5(t["value"], t["note"], m["numerator"], m["denominator"], req["beatGrouping"],
               req["sampleRate"], dotted=t.get("dotted", False))


def cycle_of(version, node, path):
    amount = node["amount"]
    return (F(unsigned(version, amount["numerator"], f"{path}.amount.numerator"),
              unsigned(version, amount["denominator"], f"{path}.amount.denominator")), node["unit"])


def answer(req):
    """The answer document of a request that names 0.6 (or the version the document names): a result or
    an error document. A request is assumed to have a valid timeline; only the position rules, which
    are what 0.6 changes, and the results are derived."""
    version = req["version"]
    op = req.get("operation", "grid")
    tl = timeline_of(req)
    divs = [int(d) for d in req.get("divisions", [])]
    nearest = req.get("frameRounding") == "nearest"
    try:
        return _answer(req, version, op, tl, divs, nearest)
    except Refusal as refusal:
        return refusal.doc


def _answer(req, version, op, tl, divs, nearest):
    if op == "grid":
        start = req["startBar"]
        if start < LOWEST_BAR:
            raise pre_roll(version, "startBar")
        assert start <= START_BAR_LIMIT
        return v6(grid_doc(tl, start, req["barCount"], divs, nearest), version)
    if op == "resolve":
        coords = [coordinate(version, p, f"points[{i}]") for i, p in enumerate(req["points"])]
        return v6(resolve_doc(tl, coords, divs, nearest), version)
    if op == "reexpress":
        insts = []
        for i, p in enumerate(req["points"]):
            insts.append(instant(version, p, f"points[{i}]"))
        return reexpress_doc6(tl, insts, req["sampleRates"], nearest, version)
    if op == "locate":
        insts = [instant(version, t, f"times[{i}]") for i, t in enumerate(req["times"])]
        for i, inst in enumerate(insts):
            check_floor(version, tl, inst, f"times[{i}]")
        return locate_doc6(tl, insts, divs, nearest, version)
    if op == "offset":
        items = []
        for i, it in enumerate(req["items"]):
            origin = coordinate(version, it["from"], f"items[{i}].from")
            amount = it["by"]["amount"]
            items.append((origin, F(signed(version, amount["numerator"], f"items[{i}].by.amount.numerator"),
                                    unsigned(version, amount["denominator"], f"items[{i}].by.amount.denominator")),
                          it["by"]["unit"]))
        return offset_doc6(tl, items, divs, nearest, version)
    if op in ("window", "count"):
        w = req["window"]
        a = signed(version, w["firstFrame"], "window.firstFrame")
        b = signed(version, w["endFrameExclusive"], "window.endFrameExclusive")
        assign = req.get("assign", "time")
        if b < a:
            raise Refusal(error_doc(version, "invalid-field", field="window.endFrameExclusive",
                                    rule="allowed-range",
                                    message="Window end frame must be at or after the first frame."))
        if a < lowest_start(tl, assign):
            raise pre_roll(version, "window.firstFrame")
        if op == "count":
            return v6(count_doc6(tl, divs, a, b, assign), version)
        return v6(window_doc6(tl, divs, a, b, assign, nearest), version)
    anchor = instant(version, req["anchor"], "anchor") if "anchor" in req else ("coord", (1, 1, F(0)))
    if "anchor" in req:
        check_floor(version, tl, anchor, "anchor")
    if op == "phase":
        amount, unit = cycle_of(version, req["cycleLength"], "cycleLength")
        insts = [instant(version, p, f"points[{i}]") for i, p in enumerate(req["points"])]
        for i, inst in enumerate(insts):
            check_floor(version, tl, inst, f"points[{i}]")
        return v6(phase_doc(tl, amount, unit, anchor, insts), version)
    if op == "unphase":
        amount, unit = cycle_of(version, req["cycleLength"], "cycleLength")
        items = [(signed(version, it["cycle"], f"items[{i}].cycle"),
                  F(unsigned(version, it["phase"]["numerator"], f"items[{i}].phase.numerator"),
                    unsigned(version, it["phase"]["denominator"], f"items[{i}].phase.denominator")))
                 for i, it in enumerate(req["items"])]
        return unphase_doc6(tl, amount, unit, anchor, items, divs, nearest, version)
    if op == "coincidence":
        cycles = [cycle_of(version, c, f"cycleLengths[{i}]") for i, c in enumerate(req["cycleLengths"])]
        count = int(req.get("count", 3))
        return v6(coincidence_doc(tl, cycles, anchor, count, divs, nearest), version)
    raise AssertionError(op)
