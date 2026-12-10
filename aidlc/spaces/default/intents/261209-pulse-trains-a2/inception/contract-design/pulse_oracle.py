"""Independent exact model of pulse trains for the A2 contract proposal.

Uses only Python Fractions. It shares no code with the engine. The proposed
semantics are: a pulse train is the lattice of instants whose measure (in the
period's unit) is  measure(anchor) + k * period  for every whole k; a pulse is
in a window [a, b) when its exact time (assign "time") or its nearest frame
(assign "nearest-frame") lies in it.

Run:  PYTHONDONTWRITEBYTECODE=1 python3 pulse_oracle.py
It prints the acceptance cases, then cross-checks them (read only) against the
shipped contract 0.7 `unphase` operation through target/release/timetravel.
"""

import json
import math
import random
import subprocess
from fractions import Fraction as F

SR = 48000
BOUND = 2**127 - 1


class Map:
    """A timeline: top-level definition plus changes (start_bar, definition)."""

    def __init__(self, top, changes=(), sr=SR):
        self.sr = sr
        self.top = top
        self.changes = list(changes)
        self.segs = [(-10**6,) + top] + [(b,) + d for b, d in changes]
        self.segs.sort(key=lambda s: s[0])

    def seg(self, bar):
        found = self.segs[0]
        for s in self.segs:
            if s[0] <= bar:
                found = s
        return found

    def whole(self, bar):
        return F(240 * self.sr) / F(self.seg(bar)[1])

    def bar_len(self, bar):
        s = self.seg(bar)
        return self.whole(bar) * F(s[2], s[3])

    def starts(self, lo=-8, hi=64):
        st = {1: F(0)}
        for b in range(1, hi):
            st[b + 1] = st[b] + self.bar_len(b)
        for b in range(0, lo - 1, -1):
            st[b] = st[b + 1] - self.bar_len(b)
        return st

    def coord_time(self, bar, span, frac, st=None):
        """The exact time of a coordinate (bar, span, fraction of the span)."""
        st = st or self.starts()
        s = self.seg(bar)
        w = self.whole(bar)
        before = sum(s[4][: span - 1])
        return st[bar] + (before + frac * s[4][span - 1]) * w / s[3]

    def span_starts(self, lo, hi):
        """Every beat-span start from bar lo to bar hi: (bar, span, exact time)."""
        st = self.starts()
        return [(b, i + 1, self.coord_time(b, i + 1, F(0), st)) for b in range(lo, hi + 1) for i in range(len(self.seg(b)[4]))]

    def coord(self, t, st):
        bar = max(b for b in st if st[b] <= t)
        s = self.seg(bar)
        w = self.whole(bar)
        x = st[bar]
        for i, g in enumerate(s[4]):
            ln = w * F(g, s[3])
            if t < x + ln:
                return (bar, i + 1, (t - x) / ln)
            x += ln
        raise ValueError("beyond the bar")

    def pieces(self, unit, lo=-8, hi=64):
        """Linear pieces (t0, t1, measure at t0, measure per frame), cached."""
        key = (unit, lo, hi)
        if not hasattr(self, "_cache"):
            self._cache = {}
        if key not in self._cache:
            self._cache[key] = self._pieces(unit, lo, hi)
        return self._cache[key]

    def _pieces(self, unit, lo, hi):
        st = self.starts(lo, hi)
        if unit in ("frames", "seconds"):
            sc = 1 if unit == "frames" else self.sr
            return [(st[lo], st[hi], st[lo] / sc, F(1, sc))]
        out = []
        if unit == "whole-notes":
            mu = {1: F(0)}
            for b in range(1, hi - 1):
                mu[b + 1] = mu[b] + self.bar_len(b) / self.whole(b)
            for b in range(0, lo - 1, -1):
                mu[b] = mu[b + 1] - self.bar_len(b) / self.whole(b)
            for b in range(lo, hi - 1):
                out.append((st[b], st[b + 1], mu[b], 1 / self.whole(b)))
        elif unit == "bars":
            for b in range(lo, hi - 1):
                out.append((st[b], st[b + 1], F(b - 1), 1 / self.bar_len(b)))
        elif unit == "spans":
            cnt = {1: F(0)}
            for b in range(1, hi - 1):
                cnt[b + 1] = cnt[b] + len(self.seg(b)[4])
            for b in range(0, lo - 1, -1):
                cnt[b] = cnt[b + 1] - len(self.seg(b)[4])
            for b in range(lo, hi - 1):
                s = self.seg(b)
                x = st[b]
                for i, g in enumerate(s[4]):
                    ln = self.whole(b) * F(g, s[3])
                    out.append((x, x + ln, cnt[b] + i, 1 / ln))
                    x += ln
        return out

    def measure(self, unit, t):
        for t0, t1, mu0, sl in self.pieces(unit):
            if t0 <= t < t1:
                return mu0 + (t - t0) * sl
        raise ValueError("outside the timeline")

    def time_at(self, unit, mu):
        for t0, t1, mu0, sl in self.pieces(unit):
            if mu0 <= mu < mu0 + (t1 - t0) * sl:
                return t0 + (mu - mu0) / sl
        raise ValueError("outside the timeline")

    def pulses(self, unit, period, anchor, a, b, assign="time"):
        """The pulses of [a, b): (k, exact time, coordinate)."""
        mu0 = self.measure(unit, anchor)
        shift = F(1, 2) if assign == "nearest-frame" else F(0)
        lo = self.measure(unit, F(a) - shift)
        hi = self.measure(unit, F(b) - shift)
        k0 = math.ceil((lo - mu0) / period)
        k1 = math.ceil((hi - mu0) / period)
        st = self.starts()
        out = []
        for k in range(k0, k1):
            t = self.time_at(unit, mu0 + k * period)
            out.append((k, t, self.coord(t, st)))
        return out

    def count(self, unit, period, anchor, a, b, assign="time"):
        mu0 = self.measure(unit, anchor)
        shift = F(1, 2) if assign == "nearest-frame" else F(0)
        lo = self.measure(unit, F(a) - shift)
        hi = self.measure(unit, F(b) - shift)
        return math.ceil((hi - mu0) / period) - math.ceil((lo - mu0) / period)


def text(t):
    f = math.floor(t)
    r = t - f
    return str(f) if r == 0 else f"{f} {r}"


def coord_text(c):
    return f"({c[0]},{c[1]},{c[2]})"


def top(tempo, num, den, grouping):
    return (F(tempo), num, den, grouping)


T120 = top(120, 4, 4, [1, 1, 1, 1])
T140 = top(140, 4, 4, [2, 2])
MAP_PLAIN = Map(T120)
MAP_TEMPO = Map(T120, [(3, top(90, 7, 8, [2, 2, 3]))])
MAP_METER = Map(T120, [(3, top(120, 7, 8, [2, 2, 3]))])
MAP_EDIT = Map(T120, [(3, top(90, 7, 8, [2, 2, 3])), (4, top(60, 7, 8, [2, 2, 3]))])
MAP_PREROLL_CHANGE = Map(T120, [(2, top(90, 7, 8, [2, 2, 3]))])
MAP_COPRIME = Map(
    top(999999999989, 4, 4, [1, 1, 1, 1]),
    [(2, top(999999999961, 4, 4, [1, 1, 1, 1])), (3, top(999999999959, 4, 4, [1, 1, 1, 1])), (4, top(999999999937, 4, 4, [1, 1, 1, 1]))],
)
MAP_RATIO = Map(top(F(400, 3), 4, 4, [1, 1, 1, 1]), [(3, top(F(267, 2), 7, 8, [2, 2, 3]))])
MAP_B = Map(T140, [(3, top(90, 7, 8, [3, 2, 2]))])
MAP_B_PLAIN = Map(T140)

# id, map, unit, period, anchor frame (exact), window, assign, anchor coordinate
CASES = [
    ("PT1 concrete case, one tempo", MAP_PLAIN, "whole-notes", F(3, 8), F(0), (0, 288000), "time", (1, 1, 0)),
    ("PT2 tempo change, whole-notes", MAP_TEMPO, "whole-notes", F(3, 8), F(0), (0, 330000), "time", (1, 1, 0)),
    ("PT3 tempo change, elapsed seconds", MAP_TEMPO, "seconds", F(3, 4), F(0), (0, 330000), "time", (1, 1, 0)),
    ("PT4 meter change, whole-notes", MAP_METER, "whole-notes", F(3, 8), F(0), (0, 300000), "time", (1, 1, 0)),
    ("PT5 meter change, half a bar", MAP_METER, "bars", F(1, 2), F(0), (0, 300000), "time", (1, 1, 0)),
    ("PT6 pre-roll, anchor bar 1", MAP_PLAIN, "whole-notes", F(3, 8), F(0), (-96000, 0), "time", (1, 1, 0)),
    ("PT7 pre-roll, anchor bar 2", MAP_PLAIN, "whole-notes", F(3, 8), F(96000), (-96000, 100000), "time", (2, 1, 0)),
    ("PT8 fractional frames across a join", MAP_B, "whole-notes", F(3, 8), F(0), (0, 330000), "time", (1, 1, 0)),
    ("PT9 spans in 7/8", MAP_METER, "spans", F(3), F(0), (0, 300000), "time", (1, 1, 0)),
    ("PT11 fractional spans period across an uneven bar", MAP_METER, "spans", F(5, 2), F(0), (0, 330000), "time", (1, 1, 0)),
    ("PT12 pre-roll with a change at bar 2", MAP_PREROLL_CHANGE, "whole-notes", F(3, 8), F(96000), (-96000, 200000), "time", (2, 1, 0)),
    ("PT13 ratio tempo, pre-roll and a change", MAP_RATIO, "whole-notes", F(3, 8), F(0), (-86400, 260000), "time", (1, 1, 0)),
    ("PX1 distinct pulses in one sample, time", MAP_PLAIN, "frames", F(1, 2), F(0), (0, 2), "time", (1, 1, 0)),
    ("PX2 distinct pulses in one sample, nearest-frame", MAP_PLAIN, "frames", F(1, 2), F(0), (0, 2), "nearest-frame", (1, 1, 0)),
    ("PT10 after an edit at bar 4", MAP_EDIT, "whole-notes", F(3, 8), F(0), (0, 500000), "time", (1, 1, 0)),
]


def coord_json(c):
    return {"bar": c[0], "span": c[1], "fraction": {"numerator": str(c[2].numerator), "denominator": str(c[2].denominator)}}


def timeline_json(m):
    def tempo(x):
        x = F(x)
        text = str(x.numerator) if x.denominator == 1 and x.numerator < 10**6 else f"{x.numerator}/{x.denominator}"
        return {"value": text, "note": "quarter"}

    t = m.top
    body = {
        "tempo": tempo(t[0]),
        "meter": {"numerator": t[1], "denominator": t[2]},
        "beatGrouping": t[3],
        "sampleRate": m.sr,
    }
    if m.changes:
        body["changes"] = [
            {"at": {"bar": b}, "tempo": tempo(d[0]), "meter": {"numerator": d[1], "denominator": d[2]}, "beatGrouping": d[3]}
            for b, d in m.changes
        ]
    return body


def engine_pulses(m, unit, period, anchor_coord, ks):
    """The shipped 0.7 `unphase` of the anchor by k whole cycles, phase 0."""
    req = {
        "version": "0.7",
        "operation": "unphase",
        **timeline_json(m),
        "cycleLength": {"amount": {"numerator": str(period.numerator), "denominator": str(period.denominator)}, "unit": unit},
        "anchor": {"coordinate": coord_json(anchor_coord)},
        "items": [{"cycle": str(k), "phase": {"numerator": "0", "denominator": "1"}} for k in ks],
    }
    out = subprocess.run(["target/release/timetravel"], input=json.dumps(req).encode(), capture_output=True)
    res = json.loads(out.stdout)
    if res.get("kind") != "unphase-result":
        raise RuntimeError(res)
    got = []
    for p in res["points"]:
        c = p["coordinate"]
        t = p["time"]
        got.append(
            (
                (c["bar"], c["span"], F(int(c["fraction"]["numerator"]), int(c["fraction"]["denominator"]))),
                int(t["frame"]) + F(int(t["remainder"]["numerator"]), int(t["remainder"]["denominator"])),
            )
        )
    return got


FLOOR_T = F(-96_000_000)  # the start of bar -999 at 120 BPM, 4/4, 48 kHz (a bar is 96,000 frames)
END_T = F(96_960_000_000)  # the end of bar 1,010,000 on the same timeline
BAR = F(96000)


def linear_count(step, anchor, a, b, assign):
    """The count formula on a timeline whose measure is linear in time, clamped to [floor, end)."""
    shift = F(1, 2) if assign == "nearest-frame" else F(0)
    lo = max(F(a) - shift, FLOOR_T)
    hi = min(F(b) - shift, END_T)
    if hi <= lo:
        return 0
    return math.ceil((hi - anchor) / step) - math.ceil((lo - anchor) / step)


def linear_pulses(step, anchor, a, b, assign):
    """The same pulses by the definition: every k whose pulse is on the timeline and whose
    frame key (floor for time, nearest for nearest-frame) is in [a, b). Small windows only."""
    shift = F(1, 2) if assign == "nearest-frame" else F(0)
    lo = max(F(a) - shift, FLOOR_T)
    hi = min(F(b) - shift, END_T)
    assert hi - lo <= 10**6, "enumerate small windows only"
    k0 = math.floor((F(a) - shift - anchor) / step) - 2
    k1 = math.ceil((F(b) - shift - anchor) / step) + 2
    out = []
    for k in range(k0, k1 + 1):
        t = anchor + k * step
        if not (FLOOR_T <= t < END_T):
            continue
        key = math.floor(t) if assign == "time" else math.floor(t + F(1, 2))
        if a <= key < b:
            out.append((k, t))
    return out


def engine_try(unit, amount, k, m=None):
    """The shipped unphase of the anchor (bar 1) by k whole cycles: does the pulse exist?"""
    m = m or MAP_PLAIN
    req = {
        "version": "0.7",
        "operation": "unphase",
        **timeline_json(m),
        "cycleLength": {"amount": {"numerator": str(amount.numerator), "denominator": str(amount.denominator)}, "unit": unit},
        "anchor": {"coordinate": coord_json((1, 1, F(0)))},
        "items": [{"cycle": str(k), "phase": {"numerator": "0", "denominator": "1"}}],
    }
    out = subprocess.run(["target/release/timetravel"], input=json.dumps(req).encode(), capture_output=True)
    res = json.loads(out.stdout or out.stderr)
    if res.get("kind") == "unphase-result":
        t = res["points"][0]["time"]
        return "exists", int(t["frame"]) + F(int(t["remainder"]["numerator"]), int(t["remainder"]["denominator"]))
    return res["code"] + " " + (res.get("limit") or {}).get("name", ""), None


def main():
    print("== acceptance cases (independent model) ==")
    all_ok = True
    for name, m, unit, period, anchor, (a, b), assign, anchor_coord in CASES:
        rows = m.pulses(unit, period, anchor, a, b, assign)
        n = m.count(unit, period, anchor, a, b, assign)
        print(f"{name}: unit {unit}, period {period}, window [{a}, {b}) {assign}, count {n}")
        for k, t, c in rows:
            print(f"    k {k:>3}  frame {text(t):>14}  {coord_text(c)}")
        ok = n == len(rows)
        # Cross-check against the shipped unphase (the same lattice, a different code path).
        if rows:
            ks = [r[0] for r in rows]
            got = engine_pulses(m, unit, period, anchor_coord, ks)
            want = [(r[2], r[1]) for r in rows]
            ok = ok and got == want
            print("    shipped unphase agrees:", got == want)
        all_ok = all_ok and ok

    print("\n== PT1 adjacent windows ==")
    for a, b in ((0, 72000), (72000, 144000), (144000, 288000)):
        r = MAP_PLAIN.pulses("whole-notes", F(3, 8), F(0), a, b)
        print(f"  [{a}, {b}): frames {[int(t) for _, t, _ in r]} count {len(r)}")

    print("\n== PT8b assignment rule, 140 BPM 4/4 (2+2), whole-note 82,285 5/7, period 3/8 ==")
    for a, b, asg in ((120000, 123429, "time"), (123429, 160000, "time"), (120000, 123429, "nearest-frame"), (123429, 160000, "nearest-frame")):
        r = MAP_B_PLAIN.pulses("whole-notes", F(3, 8), F(0), a, b, asg)
        print(f"  [{a}, {b}) {asg}: {[(k, text(t)) for k, t, _ in r]}")

    print("\n== PT10 edit at bar 4: pulses before the edit bar start (304,000) are unchanged ==")
    old = {k: t for k, t, _ in MAP_TEMPO.pulses("whole-notes", F(3, 8), F(0), 0, 500000)}
    new = {k: t for k, t, _ in MAP_EDIT.pulses("whole-notes", F(3, 8), F(0), 0, 500000)}
    for k in sorted(set(old) & set(new)):
        print(f"  k {k}: old {text(old[k])} new {text(new[k])} {'same' if old[k] == new[k] else 'moved'}")

    print("\n== 0.8 keeps every 0.7 capability: ratio tempo, pre-roll and changes, in existing operations ==")
    mg = MAP_RATIO
    tl = timeline_json(mg)
    st = mg.starts()
    print("  map: 400/3 BPM 4/4 (a whole note is 86,400 frames), then 133.5 BPM (267/2) 7/8 grouped 2+2+3 from bar 3")

    def engine_run(req):
        out = subprocess.run(["target/release/timetravel"], input=json.dumps(req).encode(), capture_output=True)
        return json.loads(out.stdout or out.stderr)

    def frame_of(pos):
        return int(pos["frame"]) + F(int(pos["remainder"]["numerator"]), int(pos["remainder"]["denominator"]))

    # GV1: resolve (an existing operation) with a ratio tempo, pre-roll bars and a change
    pts = [(0, 1, F(0)), (0, 4, F(1, 2)), (3, 1, F(0)), (3, 3, F(1, 2)), (4, 1, F(0))]
    want = [mg.coord_time(b, s, f, st) for b, s, f in pts]
    res = engine_run({"version": "0.7", "operation": "resolve", **tl, "points": [{"bar": b, "span": s, "fraction": {"numerator": str(f.numerator), "denominator": str(f.denominator)}} for b, s, f in pts]})
    got = [frame_of(p["time"]) for p in res["points"]]
    ok = got == want
    all_ok = all_ok and ok
    print(f"  GV1 resolve: {[text(t) for t in want]} shipped 0.7 agrees: {ok}")

    # GV2: window across zero with the same map
    lo, hi = -90000, 260000
    want_w = [(b, s, t) for b, s, t in mg.span_starts(-3, 6) if lo <= math.floor(t) < hi]
    res = engine_run({"version": "0.7", "operation": "window", **tl, "window": {"firstFrame": str(lo), "endFrameExclusive": str(hi)}, "divisions": [1]})
    got_w = [(p["coordinate"]["bar"], p["coordinate"]["span"], frame_of(p["time"])) for p in res["positions"]]
    ok = got_w == want_w
    all_ok = all_ok and ok
    print(f"  GV2 window [{lo}, {hi}), divisions [1]: {len(want_w)} ticks, first {text(want_w[0][2])}, last {text(want_w[-1][2])}, shipped 0.7 agrees: {ok}")
    for b, s, t in want_w:
        print(f"      ({b},{s}) at {text(t)}")

    # GV3: an omitted operation is grid; grid over bars 0 to 3
    gridreq = {"version": "0.7", **tl, "startBar": 0, "barCount": 4, "divisions": []}
    res_default = engine_run(gridreq)
    res_named = engine_run(dict(gridreq, operation="grid"))
    starts_want = [mg.starts()[b] for b in range(0, 4)]
    starts_got = [frame_of(b["start"]) for b in res_default["bars"]]
    end_want = math.ceil(mg.starts()[4])
    ok = res_default == res_named and starts_got == starts_want and int(res_default["range"]["endFrameExclusive"]) == end_want and int(res_default["range"]["firstFrame"]) == math.ceil(starts_want[0])
    all_ok = all_ok and ok
    print(f"  GV3 grid with no operation, bars 0 to 3: bar starts {[text(t) for t in starts_want]}, endFrameExclusive {end_want}; equals the named grid: {res_default == res_named}; agrees: {ok}")

    print("\n== competing errors on the shipped operations that pulses reuses (phase, unphase, window) ==")
    ph = {"version": "0.7", "operation": "phase", "tempo": {"value": "120", "note": "quarter"}, "meter": {"numerator": 4, "denominator": 4}, "beatGrouping": [1, 1, 1, 1], "sampleRate": 48000}
    one = {"amount": {"numerator": "1", "denominator": "1"}, "unit": "bars"}
    zero = {"amount": {"numerator": "0", "denominator": "1"}, "unit": "bars"}

    def anc(bar):
        return {"coordinate": {"bar": bar, "span": 1, "fraction": {"numerator": "0", "denominator": "1"}}}

    bad_point = [{"coordinate": {"bar": 1, "span": 9, "fraction": {"numerator": "0", "denominator": "1"}}}]
    unit_wrong = {"amount": {"numerator": "1", "denominator": "1"}, "unit": 5}
    entry = {"at": {"bar": 2}, "tempo": {"value": "90", "note": "quarter"}, "meter": {"numerator": 4, "denominator": 4}, "beatGrouping": [1, 1, 1, 1]}
    un = dict(ph, operation="unphase")
    win = {"version": "0.7", "operation": "window", "tempo": ph["tempo"], "meter": ph["meter"], "beatGrouping": ph["beatGrouping"], "sampleRate": 48000, "divisions": [1]}

    def sig(res):
        return (res.get("code"), res.get("field"), res.get("rule") or (res.get("limit") or {}).get("name"))

    for label, req, want_err in (
        ("phase: an unknown root member before an unknown cycleLength member", dict(ph, foo=1, cycleLength=dict(one, extra=1), anchor=anc(1), points=[]), ("invalid-field", "foo", "unknown-field")),
        ("phase: an unknown cycleLength member before an unknown anchor member", dict(ph, cycleLength=dict(one, extra=1), anchor=dict(anc(1), extra=1), points=[]), ("invalid-field", "cycleLength.extra", "unknown-field")),
        ("phase: an unknown member before a wrong-typed sampleRate", dict(ph, sampleRate="48000", cycleLength=dict(one, extra=1), anchor=anc(1), points=[]), ("invalid-field", "cycleLength.extra", "unknown-field")),
        ("phase: a wrong-typed sampleRate before an unknown member of a changes entry", dict(ph, sampleRate="48000", changes=[dict(entry, zzz=1)], cycleLength=one, anchor=anc(1), points=[]), ("invalid-field", "sampleRate", "wrong-type")),
        ("phase: a bad changes value before a wrong-typed cycleLength unit", dict(ph, changes=[dict(entry, at={"bar": 1})], cycleLength=unit_wrong, anchor=anc(1), points=[]), ("invalid-field", "changes[0].at.bar", "allowed-range")),
        ("phase: a wrong-typed cycleLength unit before an anchor with two forms", dict(ph, cycleLength=unit_wrong, anchor={"coordinate": anc(1)["coordinate"], "frame": "0"}, points=[]), ("invalid-field", "cycleLength.unit", "wrong-type")),
        ("phase: a coordinate anchor bar 1,010,001 and a bad later field", dict(ph, cycleLength=one, anchor=anc(1010001), points=bad_point), ("limit-exceeded", "anchor.coordinate.bar", "bar-number")),
        ("phase: a coordinate anchor bar -1,000 and a bad later field", dict(ph, cycleLength=one, anchor=anc(-1000), points=bad_point), ("limit-exceeded", "anchor.coordinate.bar", "pre-roll-bars")),
        ("phase: a zero cycle length before a coordinate anchor in bar 1,010,001", dict(ph, cycleLength=zero, anchor=anc(1010001), points=[]), ("invalid-field", "cycleLength.amount", "greater-than-zero")),
        ("phase: a frame anchor -96,000,001 and a bad later field", dict(ph, cycleLength=one, anchor={"frame": "-96000001"}, points=bad_point), ("invalid-field", "points[0].coordinate.span", "allowed-range")),
        ("phase: a frame anchor -96,000,001 alone", dict(ph, cycleLength=one, anchor={"frame": "-96000001"}, points=[]), ("limit-exceeded", "anchor", "pre-roll-bars")),
        ("unphase: a coordinate anchor bar 1,010,001 before a bad item", dict(un, cycleLength=one, anchor=anc(1010001), items=[{"cycle": "0", "phase": {"numerator": "5", "denominator": "2"}}]), ("limit-exceeded", "anchor.coordinate.bar", "bar-number")),
        ("unphase: a zero cycle length before a coordinate anchor in bar 1,010,001", dict(un, cycleLength=zero, anchor=anc(1010001), items=[]), ("invalid-field", "cycleLength.amount", "greater-than-zero")),
        ("window: a first frame below the floor before an end above the endpoint", dict(win, window={"firstFrame": "-96000001", "endFrameExclusive": "96960000001"}), ("limit-exceeded", "window.firstFrame", "pre-roll-bars")),
        ("window: an end before the first frame before the floor", dict(win, window={"firstFrame": "-96000002", "endFrameExclusive": "-96000003"}), ("invalid-field", "window.endFrameExclusive", "allowed-range")),
        ("window: an end above the endpoint before the positions limit", dict(win, window={"firstFrame": "0", "endFrameExclusive": "96960000001"}), ("limit-exceeded", "window.endFrameExclusive", "bar-number")),
    ):
        res = engine_run(req)
        got_err = sig(res)
        ok = got_err == want_err
        all_ok = all_ok and ok
        print(f"  {label}: {got_err}: {'ok' if ok else 'WRONG'}")

    co = dict(ph, operation="coincidence")
    for label, req, want_err in (
        ("coincidence: a coordinate anchor bar 1,010,001 alone", dict(co, cycleLengths=[one], anchor=anc(1010001), count=3), ("limit-exceeded", "anchor.coordinate.bar", "bar-number")),
        ("coincidence: a coordinate anchor bar -1,000 alone", dict(co, cycleLengths=[one], anchor=anc(-1000), count=3), ("limit-exceeded", "anchor.coordinate.bar", "pre-roll-bars")),
        ("coincidence: the count limit (5,000) before a coordinate anchor bar 1,010,001", dict(co, cycleLengths=[one], anchor=anc(1010001), count=5000), ("limit-exceeded", "count", "coincidence-count")),
        ("coincidence: a wrong-typed count before a coordinate anchor bar 1,010,001", dict(co, cycleLengths=[one], anchor=anc(1010001), count="3"), ("invalid-field", "count", "wrong-type")),
        ("coincidence: a zero cycle length before a coordinate anchor bar 1,010,001", dict(co, cycleLengths=[zero], anchor=anc(1010001), count=3), ("invalid-field", "cycleLengths[0].amount", "greater-than-zero")),
        ("coincidence: a coordinate anchor bar 1,010,001 before a bad frameRounding", dict(co, cycleLengths=[one], anchor=anc(1010001), count=3, frameRounding="bogus"), ("limit-exceeded", "anchor.coordinate.bar", "bar-number")),
        ("coincidence: a frame anchor -96,000,001 alone (derived, step 7)", dict(co, cycleLengths=[one], anchor={"frame": "-96000001"}, count=3), ("limit-exceeded", "anchor", "pre-roll-bars")),
        ("coincidence: a bad frameRounding before a frame anchor -96,000,001", dict(co, cycleLengths=[one], anchor={"frame": "-96000001"}, count=3, frameRounding="bogus"), ("invalid-field", "frameRounding", "allowed-value")),
    ):
        res = engine_run(req)
        got_err = sig(res)
        ok = got_err == want_err
        all_ok = all_ok and ok
        print(f"  {label}: {got_err}: {'ok' if ok else 'WRONG'}")

    print("\n== tiling and count agreement over random windows (both rules, every case) ==")
    rng = random.Random(20261209)
    checked = 0
    for name, m, unit, period, anchor, (lo, hi), _, _ in CASES:
        for assign in ("time", "nearest-frame"):
            for _ in range(200):
                a, b, c = sorted(rng.randrange(lo, hi + 1) for _ in range(3))
                whole = m.pulses(unit, period, anchor, a, c, assign)
                left = m.pulses(unit, period, anchor, a, b, assign)
                right = m.pulses(unit, period, anchor, b, c, assign)
                assert [x[0] for x in left] + [x[0] for x in right] == [x[0] for x in whole]
                assert m.count(unit, period, anchor, a, b, assign) + m.count(unit, period, anchor, b, c, assign) == m.count(unit, period, anchor, a, c, assign) == len(whole)
                checked += 1
    print(f"  {checked} windows: left + right = whole, count = length, no pulse twice or lost")

    print("\n== both ends of the timeline, both assignment rules (120 BPM 4/4, 48 kHz) ==")
    print(f"  lowest first frame: time {math.floor(FLOOR_T)}, nearest-frame {math.floor(FLOOR_T + F(1, 2))}")
    print(f"  highest end: time {math.ceil(END_T)}, nearest-frame {math.ceil(END_T + F(1, 2))}")
    ends = [
        ("CL1 floor, time, one bar apart", F(1), BAR, -96_000_000, -95_904_000, "time", 1),
        ("CL2 floor, nearest-frame, one bar apart", F(1), BAR, -96_000_000, -95_904_000, "nearest-frame", 1),
        ("CL3 floor, time, half-frame period", F(1, 2), F(1, 2), -96_000_000, -95_999_999, "time", 2),
        ("CL4 floor, nearest-frame, half-frame period", F(1, 2), F(1, 2), -96_000_000, -95_999_999, "nearest-frame", 1),
        ("CU1 end, time, one bar apart", F(1), BAR, 96_959_904_000, 96_960_000_000, "time", 1),
        ("CU2 end, nearest-frame, one bar apart", F(1), BAR, 96_959_904_000, 96_960_000_001, "nearest-frame", 1),
        ("CU3 end, nearest-frame, half-frame period", F(1, 2), F(1, 2), 96_960_000_000, 96_960_000_001, "nearest-frame", 1),
        ("CU4 end, time, half-frame period", F(1, 2), F(1, 2), 96_959_999_999, 96_960_000_000, "time", 2),
        ("CU5 end, time, an empty window at the end", F(1, 2), F(1, 2), 96_960_000_000, 96_960_000_000, "time", 0),
    ]
    for name, amount, step, a, b, assign, want in ends:
        got = linear_pulses(step, F(0), a, b, assign)
        n = linear_count(step, F(0), a, b, assign)
        ok = len(got) == n == want
        all_ok = all_ok and ok
        print(f"{name}: [{a}, {b}) {assign}: {len(got)} pulses, count {n}, expected {want}: {'ok' if ok else 'WRONG'}")
        for k, t in got:
            print(f"    k {k:>15}  frame {text(t)}")
    # What the clamp removes: lattice pulses that are off the timeline but would round into the window.
    below = F(-96_000_000) - F(1, 2)
    above = END_T
    assert math.floor(below + F(1, 2)) == -96_000_000, "an unclamped nearest-frame window at the floor would take it"
    assert math.floor(above + F(1, 2)) == 96_960_000_000, "an unclamped nearest-frame window at the end would take it"
    print(f"  without the clamp CL4 would also hold the pulse at {text(below)} (nearest frame -96000000)")
    print(f"  without the clamp CU2 and CU3 would also hold the pulse at the end of the timeline, {int(above)}")
    print("  the shipped unphase agrees on which pulses exist:")
    for unit, amount, k, want in (
        ("bars", F(1), -1000, "exists"),
        ("bars", F(1), -1001, "limit-exceeded pre-roll-bars"),
        ("bars", F(1), 1009999, "exists"),
        ("bars", F(1), 1010000, "limit-exceeded bar-number"),
        ("frames", F(1, 2), -192000000, "exists"),
        ("frames", F(1, 2), -192000001, "limit-exceeded pre-roll-bars"),
        ("frames", F(1, 2), 193919999999, "exists"),
        ("frames", F(1, 2), 193920000000, "limit-exceeded bar-number"),
    ):
        res, t = engine_try(unit, amount, k)
        ok = res == want
        all_ok = all_ok and ok
        print(f"    {unit} {amount}, k {k}: {res}{'' if t is None else ' at ' + text(t)}: {'ok' if ok else 'WRONG'}")

    print("\n== the count against the 10,000 limit ==")
    for a, b in ((0, 10000), (0, 10001), (0, 96_960_000_000)):
        n = linear_count(F(1), F(0), a, b, "time")
        verdict = "answers" if n <= 10000 else "is refused (limit-exceeded, limit pulses)"
        print(f"  period 1 frame, [{a}, {b}): count {n}; pulses {verdict}; pulse-count answers {n}")
    n = linear_count(F(1, 10**30), F(0), 0, 10**9, "time")
    print(f"  period 1/10^30 frames, [0, 10^9): the count is {n}, above 2^127 - 1: {n > BOUND}; both operations: unrepresentable-value at window")

    print("\n== a pulse whose time cannot be written, where the count can (four coprime 12-digit tempos) ==")
    tempos = [999999999989, 999999999961, 999999999959, 999999999937]
    lens = [F(240 * SR) / F(t) for t in tempos]
    start = {1: F(0)}
    for b in range(1, 5):
        start[b + 1] = start[b] + lens[min(b - 1, 3)]
    fits = lambda x: max(x.numerator, x.denominator) <= BOUND
    print(f"  start of bar 4 fits: {fits(start[4])}; start of bar 5 fits: {fits(start[5])}")
    start_100001 = start[4] + (100001 - 4) * lens[3]
    print(f"  start of bar 100,001 (pulse 1 of a 100,000-bar cycle from bar 1) fits: {fits(start_100001)}")
    t = F(2)
    bar = 4 + math.floor((t - start[4]) / lens[3])
    measure = (bar - 1) + (t - (start[4] + (bar - 4) * lens[3])) / lens[3]
    count = math.ceil(measure / 100000) - 0
    print(f"  window [0, 2): the bar-space measure at frame 2 is about {float(measure):.1f}, so the count is {count}")
    res, _ = engine_try("bars", F(100000), 1, MAP_COPRIME)
    print(f"  shipped unphase, cycle 1 of 100,000 bars: {res}")
    all_ok = all_ok and (not fits(start_100001)) and fits(start[4]) and (not fits(start[5])) and count == 2 and res.startswith("unrepresentable-value")

    print("\n== output size and limits ==")
    big = "9" * 39
    pos = {
        "coordinate": {"bar": 1010000, "span": 32, "fraction": {"numerator": big, "denominator": big}},
        "time": {"frame": "-" + big, "remainder": {"numerator": big, "denominator": big}},
        "elapsedSeconds": {"numerator": "-" + big, "denominator": big},
        "frames": ["-" + big, "-" + big],
        "nearestFrame": "-" + big,
        "cycle": "-" + big,
    }
    worst = len(json.dumps(pos, separators=(",", ":"))) + 1
    typical = len(
        json.dumps(
            {
                "coordinate": {"bar": 12, "span": 3, "fraction": {"numerator": "1", "denominator": "2"}},
                "time": {"frame": "36000", "remainder": {"numerator": "0", "denominator": "1"}},
                "elapsedSeconds": {"numerator": "3", "denominator": "4"},
                "frames": ["36000"],
                "cycle": "1",
            },
            separators=(",", ":"),
        )
    ) + 1
    print(f"  one pulse position, typical {typical} bytes, worst case (every number 39 digits, bar 1,010,000) {worst} bytes")
    for limit in (10000, 200000):
        print(f"  {limit} pulses: typical {limit * typical / 1e6:.2f} MB, worst case {limit * worst / 1e6:.2f} MB")
    print(f"  2^127 - 1 = {BOUND} ({len(str(BOUND))} digits)")
    return 0 if all_ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
