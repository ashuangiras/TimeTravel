"""Independent exact model of contract 0.8 for the ramp spike.

Python `Fraction` only. It shares no code with the engine, and it reads only the request
document (the strings actually sent, tempo texts included), never the generator's intent.

`expected(request)` answers what contract 0.8 must return, field by field, together with the
largest component of that answer (`maxmag`). If a required exact component of the answer is
above 2^127 - 1 the engine must refuse with `unrepresentable-value`; the oracle then reports
`refusal` and keeps the exact would-be answer so the magnitude can be shown.

Scope (what the spike asks): the twelve operations over a map whose requested divisions are all
available (a step of one frame or more). Anything else raises `Unsupported`.
"""

import bisect
import math
import re
from fractions import Fraction as F

BOUND = 2**127 - 1
PULSE_LIMIT = 10000


class Unsupported(Exception):
    """A request outside what this oracle models (never silently approximated)."""


class Expected:
    def __init__(self, result, maxmag, refusal, detail=""):
        self.result = result
        self.maxmag = maxmag
        self.refusal = refusal  # None, "unrepresentable-value" or "limit-exceeded"
        self.detail = detail


# ---------------------------------------------------------------- small helpers


def parse_tempo(text):
    if re.fullmatch(r"[0-9]+/[0-9]+", text) or re.fullmatch(r"[0-9]+(\.[0-9]+)?", text):
        return F(text)
    raise Unsupported("tempo text %r" % text)


def fr(value):
    value = F(value)
    return {"numerator": str(value.numerator), "denominator": str(value.denominator)}


def parse_fr(obj):
    return F(int(obj["numerator"]), int(obj["denominator"]))


def fpos(t):
    """A frame position: whole frame and exact remainder."""
    t = F(t)
    frame = math.floor(t)
    return {"frame": str(frame), "remainder": fr(t - frame)}


def frames_of(t):
    t = F(t)
    frame = math.floor(t)
    return [str(frame)] if t == frame else [str(frame), str(frame + 1)]


def lcm_fraction(a, b):
    """lcm(a/b, c/d) = lcm(a, c) / gcd(b, d) for fractions in lowest terms."""
    a, b = F(a), F(b)
    num = a.numerator * b.numerator // math.gcd(a.numerator, b.numerator)
    den = math.gcd(a.denominator, b.denominator)
    return F(num, den)


# ---------------------------------------------------------------- the map


class Map:
    def __init__(self, sample_rate, segments):
        # segments: [(bar, tempo Fraction, num, den, grouping)] with the first at bar 1
        self.sr = sample_rate
        self.segs = segments
        self.seg_bars = [s[0] for s in segments]
        self._starts = [F(0)]  # start of bar 1, 2, ...
        self._mu_wn = [F(0)]  # whole notes elapsed at the start of bar 1, 2, ...
        self._sp = [0]  # spans before bar 1, 2, ...
        self.has_changes = len(segments) > 1

    @classmethod
    def from_request(cls, req):
        def defn(bar, tempo, meter, grouping):
            if tempo.get("note") != "quarter" or tempo.get("dotted"):
                raise Unsupported("counted note")
            return (bar, parse_tempo(tempo["value"]), meter["numerator"], meter["denominator"], list(grouping))

        segs = [defn(1, req["tempo"], req["meter"], req["beatGrouping"])]
        for c in req.get("changes") or []:
            segs.append(defn(c["at"]["bar"], c["tempo"], c["meter"], c["beatGrouping"]))
        return cls(req["sampleRate"], segs)

    # --- per bar
    def seg(self, bar):
        i = bisect.bisect_right(self.seg_bars, bar) - 1
        return self.segs[max(i, 0)]

    def whole(self, bar):
        return F(240 * self.sr) / self.seg(bar)[1]

    def grouping(self, bar):
        return self.seg(bar)[4]

    def n_spans(self, bar):
        return len(self.grouping(bar))

    def bar_len(self, bar):
        s = self.seg(bar)
        return self.whole(bar) * s[2] / s[3]

    def _ensure(self, hi):
        while len(self._starts) < hi:
            b = len(self._starts)  # the bar whose end we add
            self._starts.append(self._starts[-1] + self.bar_len(b))
            s = self.seg(b)
            self._mu_wn.append(self._mu_wn[-1] + F(s[2], s[3]))
            self._sp.append(self._sp[-1] + len(s[4]))

    def bar_start(self, bar):
        if bar <= 1:
            return (bar - 1) * self.bar_len(1)
        self._ensure(bar)
        return self._starts[bar - 1]

    def mu_wn_start(self, bar):
        if bar <= 1:
            s = self.seg(1)
            return (bar - 1) * F(s[2], s[3])
        self._ensure(bar)
        return self._mu_wn[bar - 1]

    def span_count(self, bar):
        if bar <= 1:
            return (bar - 1) * self.n_spans(1)
        self._ensure(bar)
        return self._sp[bar - 1]

    def bar_of(self, t):
        t = F(t)
        if t < 0:
            return 1 + math.floor(t / self.bar_len(1))
        hi = 2
        while True:
            self._ensure(hi + 1)
            if self._starts[hi - 1] > t:
                break
            hi *= 2
        return bisect.bisect_right(self._starts, t, 0, hi)

    # --- coordinates
    def span_offset(self, bar, span):
        """Whole-note-independent beat-group units before `span` in the bar."""
        return sum(self.grouping(bar)[: span - 1])

    def coord_time(self, bar, span, fraction):
        s = self.seg(bar)
        g = s[4]
        return self.bar_start(bar) + (sum(g[: span - 1]) + F(fraction) * g[span - 1]) * self.whole(bar) / s[3]

    def coord(self, t):
        t = F(t)
        bar = self.bar_of(t)
        s = self.seg(bar)
        w = self.whole(bar)
        x = self.bar_start(bar)
        for i, g in enumerate(s[4]):
            length = w * g / s[3]
            if t < x + length or i == len(s[4]) - 1:
                return (bar, i + 1, (t - x) / length)
            x += length
        raise AssertionError("unreachable")

    # --- measures
    def measure(self, unit, t):
        t = F(t)
        if unit == "frames":
            return t
        if unit == "seconds":
            return t / self.sr
        bar = self.bar_of(t)
        if unit == "whole-notes":
            return self.mu_wn_start(bar) + (t - self.bar_start(bar)) / self.whole(bar)
        if unit == "bars":
            return (bar - 1) + (t - self.bar_start(bar)) / self.bar_len(bar)
        if unit == "spans":
            b, span, f = self.coord(t)
            return self.span_count(b) + (span - 1) + f
        raise ValueError(unit)

    def time_at(self, unit, mu):
        mu = F(mu)
        if unit == "frames":
            return mu
        if unit == "seconds":
            return mu * self.sr
        if unit == "bars":
            k = math.floor(mu)
            return self.bar_start(k + 1) + (mu - k) * self.bar_len(k + 1)
        if unit == "whole-notes":
            if mu < 0:
                s = self.seg(1)
                per = F(s[2], s[3])
                k = math.floor(mu / per)
                bar = 1 + k
            else:
                bar = self._bar_by(self.mu_wn_start, mu)
            return self.bar_start(bar) + (mu - self.mu_wn_start(bar)) * self.whole(bar)
        if unit == "spans":
            if mu < 0:
                n = self.n_spans(1)
                bar = 1 + math.floor(mu / n)
            else:
                bar = self._bar_by(self.span_count, mu)
            rest = mu - self.span_count(bar)
            span = min(math.floor(rest), self.n_spans(bar) - 1)
            return self.coord_time(bar, span + 1, rest - span)
        raise ValueError(unit)

    def _bar_by(self, start_of, value):
        """The bar b >= 1 with start_of(b) <= value < start_of(b + 1)."""
        hi = 2
        while start_of(hi) <= value:
            hi *= 2
        lo = 1
        while lo + 1 < hi:
            mid = (lo + hi) // 2
            if start_of(mid) <= value:
                lo = mid
            else:
                hi = mid
        return lo

    # --- ticks and divisions
    def check_available(self, bar, divisions):
        s = self.seg(bar)
        for d in divisions:
            for g in s[4]:
                if self.whole(bar) * g / s[3] / d < 1:
                    raise Unsupported("division %d unavailable in bar %d" % (d, bar))

    def reach(self, fraction, divisions):
        return sorted(d for d in set(divisions) if (F(fraction) * d).denominator == 1)

    def ticks(self, bar, divisions):
        """The distinct ticks of one bar: [(span, fraction, time, reaching divisions)]."""
        if not divisions:
            return []
        self.check_available(bar, divisions)
        out = []
        for span in range(1, self.n_spans(bar) + 1):
            fractions = sorted({F(j, d) for d in set(divisions) for j in range(d)})
            for f in fractions:
                out.append((span, f, self.coord_time(bar, span, f), self.reach(f, divisions)))
        return out

    def ticks_between(self, lo, hi, divisions):
        """Ticks with lo <= time < hi, in musical order, with their bar."""
        out = []
        if not divisions or hi <= lo:
            return out
        for bar in range(self.bar_of(lo), self.bar_of(F(hi) - F(1, 10**30)) + 1):
            for span, f, t, reach in self.ticks(bar, divisions):
                if lo <= t < hi:
                    out.append((bar, span, f, t, reach))
        return out


# ---------------------------------------------------------------- results


def position(m, t, divisions=None, nearest=False, coord=None):
    bar, span, f = coord if coord is not None else m.coord(t)
    out = {
        "coordinate": {"bar": bar, "span": span, "fraction": fr(f)},
        "time": fpos(t),
        "elapsedSeconds": fr(F(t) / m.sr),
        "frames": frames_of(t),
    }
    if nearest:
        out["nearestFrame"] = str(math.floor(F(t) + F(1, 2)))
    if divisions is not None:
        out["divisions"] = divisions
    return out


def _coord_input(c):
    return (c["bar"], c["span"], parse_fr(c["fraction"]))


def _instant(m, inst, default_origin=True):
    if "coordinate" in inst:
        b, s, f = _coord_input(inst["coordinate"])
        return m.coord_time(b, s, f)
    if "frame" in inst:
        return F(int(inst["frame"])) + (parse_fr(inst["remainder"]) if "remainder" in inst else 0)
    if "seconds" in inst:
        return parse_fr(inst["seconds"]) * m.sr
    raise Unsupported("instant form")


def _origin_instant(req):
    return req.get("anchor") or {"coordinate": {"bar": 1, "span": 1, "fraction": fr(0)}}


def _window(req):
    a, b = int(req["window"]["firstFrame"]), int(req["window"]["endFrameExclusive"])
    return a, b, {"firstFrame": str(a), "endFrameExclusive": str(b), "frameCount": str(b - a)}


def _cycle(req):
    c = req["cycleLength"]
    return parse_fr(c["amount"]), c["unit"]


def _summary(m, req):
    amount, unit = _cycle(req)
    if unit not in ("frames", "seconds"):
        if not m.has_changes:
            raise Unsupported("cycle summary of a non-elapsed unit without changes")
        return {}
    frames = amount if unit == "frames" else amount * m.sr
    return {"cycleFrames": fr(frames), "loopCycles": str(frames.denominator), "loopFrames": str(frames.numerator)}


def op_grid(m, req):
    first, count = req["startBar"], req["barCount"]
    divisions = req.get("divisions", [])
    start, end = m.bar_start(first), m.bar_start(first + count)
    bars, positions = [], []
    for bar in range(first, first + count):
        s = m.seg(bar)
        w = m.whole(bar)
        t = m.bar_start(bar)
        spans = []
        for i, g in enumerate(s[4]):
            nxt = t + w * g / s[3]
            spans.append({"span": i + 1, "start": fpos(t), "end": fpos(nxt)})
            t = nxt
        bars.append({"bar": bar, "start": fpos(m.bar_start(bar)), "end": fpos(m.bar_start(bar + 1)), "beatSpans": spans})
        for span, f, tt, reach in m.ticks(bar, divisions):
            positions.append(position(m, tt, reach, coord=(bar, span, f)))
    return {
        "kind": "grid-result",
        "range": {
            "startBar": first,
            "barCount": count,
            "firstFrame": str(math.ceil(start)),
            "endFrameExclusive": str(math.ceil(end)),
            "frameCount": str(math.ceil(end) - math.ceil(start)),
        },
        "bars": bars,
        "positions": positions,
        "unavailableSpans": [],
    }


def op_resolve(m, req):
    divisions = req.get("divisions", [])
    points = []
    for c in req["points"]:
        bar, span, f = _coord_input(c)
        if divisions:
            m.check_available(bar, divisions)
        points.append(position(m, m.coord_time(bar, span, f), m.reach(f, divisions), coord=(bar, span, f)))
    return {"kind": "resolve-result", "points": points, "unavailableSpans": []}


def op_reexpress(m, req):
    out = []
    for p in req["points"]:
        if "coordinate" in p:
            b, s, f = _coord_input(p["coordinate"])
            t = m.coord_time(b, s, f)
        else:
            t = F(int(p["frame"])) + (parse_fr(p["remainder"]) if "remainder" in p else 0)
        at = []
        for rate in req["sampleRates"]:
            tr = t * rate / m.sr
            at.append({"sampleRate": rate, "time": fpos(tr), "frames": frames_of(tr)})
        out.append({"elapsedSeconds": fr(t / m.sr), "atRates": at})
    return {"kind": "reexpress-result", "points": out}


def op_locate(m, req):
    if req.get("divisions"):
        raise Unsupported("quantized locate")
    located = []
    for tm in req["times"]:
        if "frame" in tm:
            t = F(int(tm["frame"])) + (parse_fr(tm["remainder"]) if "remainder" in tm else 0)
        else:
            t = parse_fr(tm["seconds"]) * m.sr
        located.append({"point": position(m, t, [])})
    return {"kind": "locate-result", "located": located, "unavailableSpans": []}


def _target_time(m, t0, unit, amount):
    if unit == "frames":
        return t0 + amount
    if unit == "seconds":
        return t0 + amount * m.sr
    return m.time_at(unit, m.measure(unit, t0) + amount)


def op_offset(m, req):
    divisions = req.get("divisions", [])
    points = []
    for item in req["items"]:
        b, s, f = _coord_input(item["from"])
        t0 = m.coord_time(b, s, f)
        by = item["by"]
        t = _target_time(m, t0, by["unit"], parse_fr(by["amount"]))
        if divisions:
            raise Unsupported("offset with divisions")
        points.append(position(m, t, []))
    return {"kind": "offset-result", "points": points, "unavailableSpans": []}


def op_window(m, req, count_only):
    a, b, win = _window(req)
    divisions = req.get("divisions", [])
    assign = req.get("assign", "time")
    nearest = assign == "nearest-frame" or req.get("frameRounding") == "nearest"
    shift = F(1, 2) if assign == "nearest-frame" else F(0)
    ticks = m.ticks_between(F(a) - shift, F(b) - shift, divisions)
    if count_only:
        return {"kind": "count-result", "window": win, "count": str(len(ticks)), "unavailableSpans": []}
    positions = [position(m, t, reach, nearest, coord=(bar, span, f)) for bar, span, f, t, reach in ticks]
    return {"kind": "window-result", "window": win, "positions": positions, "unavailableSpans": []}


def op_phase(m, req):
    amount, unit = _cycle(req)
    anchor = m.measure(unit, _instant(m, _origin_instant(req)))
    points = []
    for inst in req["points"]:
        t = _instant(m, inst)
        x = (m.measure(unit, t) - anchor) / amount
        cycle = math.floor(x)
        bar, span, f = m.coord(t)
        points.append({"coordinate": {"bar": bar, "span": span, "fraction": fr(f)}, "cycle": str(cycle), "phase": fr(x - cycle)})
    out = {"kind": "phase-result"}
    out.update(_summary(m, req))
    out["points"] = points
    return out


def op_unphase(m, req):
    amount, unit = _cycle(req)
    divisions = req.get("divisions", [])
    anchor = m.measure(unit, _instant(m, _origin_instant(req)))
    points = []
    for item in req["items"]:
        x = F(int(item["cycle"])) + parse_fr(item["phase"])
        t = m.time_at(unit, anchor + x * amount)
        bar, span, f = m.coord(t)
        if divisions:
            m.check_available(bar, divisions)
        points.append(position(m, t, m.reach(f, divisions), coord=(bar, span, f)))
    out = {"kind": "unphase-result"}
    out.update(_summary(m, req))
    out["points"] = points
    out["unavailableSpans"] = []
    return out


def op_coincidence(m, req):
    if not m.has_changes:
        raise Unsupported("coincidence without changes")
    divisions = req.get("divisions", [])
    lengths = [(parse_fr(c["amount"]), c["unit"]) for c in req["cycleLengths"]]
    elapsed = ("frames", "seconds")
    cls = "elapsed" if lengths[0][1] in elapsed else lengths[0][1]
    for _, unit in lengths:
        if ("elapsed" if unit in elapsed else unit) != cls:
            raise Unsupported("unit-mix")
    in_class = [a * m.sr if u == "seconds" else a for a, u in lengths]
    period = in_class[0]
    for x in in_class[1:]:
        period = lcm_fraction(period, x)
    unit = "frames" if cls == "elapsed" else cls
    anchor = m.measure(unit, _instant(m, _origin_instant(req)))
    out = {"kind": "coincidence-result"}
    if cls == "elapsed":
        out["periodFrames"] = fr(period)
        out["periodSeconds"] = fr(period / m.sr)
    elif cls == "spans":
        out["periodSpans"] = fr(period)
    elif cls == "bars":
        out["periodBars"] = fr(period)
    else:
        out["periodWholeNotes"] = fr(period)
    points = []
    for k in range(req.get("count", 3)):
        t = m.time_at(unit, anchor + k * period)
        bar, span, f = m.coord(t)
        if divisions:
            m.check_available(bar, divisions)
        points.append(position(m, t, m.reach(f, divisions), coord=(bar, span, f)))
    out["points"] = points
    out["unavailableSpans"] = []
    return out


def op_pulses(m, req, count_only):
    a, b, win = _window(req)
    amount, unit = _cycle(req)
    assign = req.get("assign", "time")
    nearest = assign == "nearest-frame" or req.get("frameRounding") == "nearest"
    shift = F(1, 2) if assign == "nearest-frame" else F(0)
    mu0 = m.measure(unit, _instant(m, _origin_instant(req)))
    lo = m.measure(unit, F(a) - shift)
    hi = m.measure(unit, F(b) - shift)
    k0 = math.ceil((lo - mu0) / amount)
    k1 = math.ceil((hi - mu0) / amount)
    if count_only:
        return {"kind": "pulse-count-result", "window": win, "count": str(max(0, k1 - k0))}, k1 - k0
    positions = []
    if k1 - k0 <= PULSE_LIMIT:
        for k in range(k0, k1):
            t = m.time_at(unit, mu0 + k * amount)
            p = position(m, t, None, nearest)
            p["cycle"] = str(k)
            positions.append(p)
    return {"kind": "pulses-result", "window": win, "positions": positions}, k1 - k0


# ---------------------------------------------------------------- entry points


def max_component(obj):
    """The largest magnitude of any integer (number or canonical decimal text) in a document."""
    best = 0
    stack = [obj]
    while stack:
        x = stack.pop()
        if isinstance(x, dict):
            stack.extend(x.values())
        elif isinstance(x, list):
            stack.extend(x)
        elif isinstance(x, bool):
            continue
        elif isinstance(x, int):
            best = max(best, abs(x))
        elif isinstance(x, str) and re.fullmatch(r"-?[0-9]+", x):
            best = max(best, abs(int(x)))
    return best


def margin(maxmag):
    """(bits, ratio): how far below 2^127 - 1 the largest component is."""
    maxmag = max(int(maxmag), 1)
    return math.log2(BOUND) - math.log2(maxmag), F(BOUND, maxmag)


def expected(req, model=None):
    m = model if model is not None else Map.from_request(req)
    op = req.get("operation", "grid")
    count = None
    if op == "grid":
        result = op_grid(m, req)
    elif op == "resolve":
        result = op_resolve(m, req)
    elif op == "reexpress":
        result = op_reexpress(m, req)
    elif op == "locate":
        result = op_locate(m, req)
    elif op == "offset":
        result = op_offset(m, req)
    elif op == "window":
        result = op_window(m, req, False)
    elif op == "count":
        result = op_window(m, req, True)
    elif op == "phase":
        result = op_phase(m, req)
    elif op == "unphase":
        result = op_unphase(m, req)
    elif op == "coincidence":
        result = op_coincidence(m, req)
    elif op == "pulses":
        result, count = op_pulses(m, req, False)
    elif op == "pulse-count":
        result, count = op_pulses(m, req, True)
    else:
        raise Unsupported(op)
    result = {"kind": result["kind"], "version": req["version"], **{k: v for k, v in result.items() if k != "kind"}}
    maxmag = max(max_component(result), count if count is not None and count > 0 else 0)
    refusal = None
    detail = ""
    if maxmag > BOUND:
        refusal = "unrepresentable-value"
        detail = "largest component has %d digits" % len(str(maxmag))
    elif op == "pulses" and count is not None and count > PULSE_LIMIT:
        refusal = "limit-exceeded"
        detail = "%d pulses" % count
    return Expected(result, maxmag, refusal, detail)


def compare(want, got, path=""):
    """Every difference between two documents, exactly (text and integers by `==`)."""
    diffs = []
    if isinstance(want, dict) and isinstance(got, dict):
        for k in sorted(set(want) | set(got)):
            here = "%s.%s" % (path, k) if path else k
            if k not in got:
                diffs.append("%s: missing in actual (expected %r)" % (here, _short(want[k])))
            elif k not in want:
                diffs.append("%s: extra in actual (%r)" % (here, _short(got[k])))
            else:
                diffs.extend(compare(want[k], got[k], here))
    elif isinstance(want, list) and isinstance(got, list):
        if len(want) != len(got):
            diffs.append("%s: length expected %d, actual %d" % (path or "$", len(want), len(got)))
        for i, (w, g) in enumerate(zip(want, got)):
            diffs.extend(compare(w, g, "%s[%d]" % (path, i)))
    elif type(want) is not type(got) or want != got:
        diffs.append("%s: expected %r, actual %r" % (path or "$", _short(want), _short(got)))
    return diffs


def _short(x):
    text = repr(x)
    return text if len(text) <= 80 else text[:77] + "..."
