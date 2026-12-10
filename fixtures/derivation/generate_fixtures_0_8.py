"""Derive the TimeTravel 0.8 fixtures (pulse trains) from an independent exact model.

    python3 fixtures/derivation/generate_fixtures_0_8.py

Writes (relative to the repository root, and nowhere else) the files of `fixtures/contract-0.8/` (`grid/`,
`ops/` and `raw/`) and `fixtures/derivation/MANIFEST-0.8.sha256` (SHA-256 of the scripts and of every file of
`fixtures/contract-0.8/`). It never touches an earlier manifest or any fixture of an earlier contract.

The pulse model below is exact `Fraction` arithmetic over the timeline map of `model_0_7.py`; it shares no code
with the engine. A pulse is the instant whose measure (in the cycle length's unit) is measure(anchor) +
k * cycleLength for a whole k; a window [a, b) holds the pulses whose exact time (assign "time") or nearest
frame (assign "nearest-frame") lies in it, on the timeline [start of bar -999, end of bar 1,010,000). Every
request value and every expected document is computed by the model, never typed by hand and never taken from
the engine. The only literals are the prose of the descriptions, the error messages of the contract (read from
`crates/timetravel-contract/src/messages.rs`) and the numbers the design states, which the gate below checks
before anything is written. Standard library only; not run by scripts/check.sh.
"""
import hashlib
import json
import math
import random
import sys
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import generate_fixtures as G  # noqa: E402  (request, raw_text, result_text, compact)
import generate_fixtures_0_5 as G5  # noqa: E402  (grid_text)
import model_0_5 as M5  # noqa: E402
import model_0_6 as M6  # noqa: E402
import model_0_7 as M7  # noqa: E402
from model import D127, ce, exact_time_of, fl, fr  # noqa: E402
from model_0_5 import TL5  # noqa: E402

ROOT = HERE.parents[1]
OUT = "fixtures/contract-0.8"
VERSION = "0.8"
PULSES_LIMIT = 10_000

TA = TL5("120", "quarter", 4, 4, [1, 1, 1, 1], 48000)          # a whole note is 96,000 frames
T7 = TL5("90", "quarter", 7, 8, [2, 2, 3], 48000)
TR = TL5("400/3", "quarter", 4, 4, [1, 1, 1, 1], 48000)        # a whole note is 86,400 frames
TS = TL5("267/2", "quarter", 7, 8, [2, 2, 3], 48000)
TQ = [TL5(f"{p}/1", "quarter", 4, 4, [1, 1, 1, 1], 48000)
      for p in (999999999989, 999999999961, 999999999959, 999999999937)]

FIXTURES = []
_names = set()


# ----------------------------------------------------------------------------- requests
def coord(b, s, f=0):
    return {"bar": b, "span": s, "fraction": fr(F(f))}


def entry(bar, tl):
    t = tl.json()
    return {"at": {"bar": bar}, "tempo": t["tempo"], "meter": t["meter"], "beatGrouping": t["beatGrouping"]}


def req(op, tl, changes=(), version=VERSION, **fields):
    r = G.request(op, tl, version)
    if changes:
        r["changes"] = [entry(*c) for c in changes]
    r.update(fields)
    return r


def pulse_req(op, tl, changes, amount, unit, window, anchor=None, assign=None, rounding=False):
    fields = {"cycleLength": {"amount": fr(F(amount)), "unit": unit}}
    if anchor is not None:
        fields["anchor"] = anchor
    fields["window"] = {"firstFrame": str(window[0]), "endFrameExclusive": str(window[1])}
    if assign:
        fields["assign"] = assign
    if rounding:
        fields["frameRounding"] = "nearest"
    return req(op, tl, changes, **fields)


def at(b, s, f=0):
    return {"coordinate": coord(b, s, f)}


# ----------------------------------------------------------------------------- the pulse model
def mp_of(r):
    parsed = json.loads(json.dumps(r))
    return M7.build_map(parsed, M7.validate_changes(parsed["version"], parsed, parsed["operation"]))


def lattice(mp, amount, unit, ta, lo, hi):
    """The measure line of a train and the cycle indices k0 <= k < k1 whose pulses are in [lo, hi)."""
    step = amount * mp.rate if unit == "seconds" else amount
    mode = unit if unit in ("whole-notes", "bars", "spans") else "frames"
    mu0 = mp.measure(mode, ta)
    if hi <= lo:
        return mode, step, mu0, 0, 0
    return (mode, step, mu0, ce((mp.measure(mode, lo) - mu0) / step),
            ce((mp.measure(mode, hi) - mu0) / step))


def run_pulses(r):
    """The answer document of a pulses or pulse-count request that names 0.8 (the refusals the fixtures need:
    the checks of a coordinate anchor, the window and the count, in the order of the contract)."""
    version, op = r["version"], r["operation"]
    mp = mp_of(r)
    w = r["window"]
    a = M6.signed(version, w["firstFrame"], "window.firstFrame")
    b = M6.signed(version, w["endFrameExclusive"], "window.endFrameExclusive")
    if b < a:
        raise M7.invalid(version, "window.endFrameExclusive", "allowed-range",
                         "Window end frame must be at or after the first frame.")
    amount, unit = M7.cycle_of(version, r["cycleLength"], "cycleLength")
    anchor = r.get("anchor", at(1, 1))
    ta = M7.anchor_of(version, r, mp) if "coordinate" in anchor else None
    assign = r.get("assign", "time")
    if assign not in ("time", "nearest-frame"):
        raise M7.invalid(version, "assign", "allowed-value", "Assign must be one of time or nearest-frame.")
    if ta is None:
        ta = M7.anchor_of(version, r, mp)
    low, end = mp.low(), mp.end()
    if a < (fl(low) if assign == "time" else fl(low + F(1, 2))):
        raise M6.pre_roll(version, "window.firstFrame")
    if b > (ce(end) if assign == "time" else ce(end + F(1, 2))):
        raise M7.limit_refusal(version, "window.endFrameExclusive", "bar-number", M7.LAST_BAR,
                               f"Window end frame is past the end of bar {M7.LAST_BAR}.")
    lo, hi = M7.interval_map(mp, a, b, assign)
    mode, step, mu0, k0, k1 = lattice(mp, amount, unit, ta, lo, hi)
    count = k1 - k0
    window = {"firstFrame": str(a), "endFrameExclusive": str(b), "frameCount": str(b - a)}
    if count > D127:
        raise M6.unrepresentable(version, "window")
    if op == "pulse-count":
        return {"kind": "pulse-count-result", "version": version, "window": window, "count": str(count)}
    if count > PULSES_LIMIT:
        raise M7.limit_refusal(
            version, None, "pulses", PULSES_LIMIT,
            f"This request would list {count} pulses; at most {PULSES_LIMIT} are listed.",
            f"Use a shorter window or a longer cycle length, or ask pulse-count, which answers {count}.")
    nearest = assign == "nearest-frame" or r.get("frameRounding") == "nearest"
    positions = []
    for k in range(k0, k1):
        doc = M7.position_at(mp, mp.time_of(mode, mu0 + k * step), (), nearest)
        del doc["divisions"]
        doc["cycle"] = str(k)
        positions.append(M7.fitting(doc, version, "window"))
    return {"kind": "pulses-result", "version": version, "window": window, "positions": positions}


def answer(r):
    try:
        return run_pulses(r)
    except M7.Refusal as refusal:
        return refusal.doc


def derive_at_0_7(r):
    """An existing operation at 0.8 is its 0.7 answer with the version written back (the design's rule)."""
    doc = M7.answer(json.loads(json.dumps(dict(r, version="0.7"))))
    return dict(doc, version=VERSION)


def times(doc):
    return [exact_time_of(p) for p in doc["positions"]]


def cycles(doc):
    return [int(p["cycle"]) for p in doc["positions"]]


def coords(doc):
    return [(p["coordinate"]["bar"], p["coordinate"]["span"],
             F(int(p["coordinate"]["fraction"]["numerator"]), int(p["coordinate"]["fraction"]["denominator"])))
            for p in doc["positions"]]


def unphase_check(r, doc):
    """Every pulse is the anchor offset by k whole cycles: compared with the 0.7 `unphase` of the model."""
    items = [{"cycle": c, "phase": fr(F(0))} for c in (p["cycle"] for p in doc["positions"])]
    u = {key: r[key] for key in r if key not in ("operation", "window", "assign", "frameRounding")}
    u.update(version="0.7", operation="unphase", items=items)
    got = M7.answer(u)
    assert got["kind"] == "unphase-result", got
    assert [p["time"] for p in got["points"]] == [p["time"] for p in doc["positions"]]
    assert [p["coordinate"] for p in got["points"]] == [p["coordinate"] for p in doc["positions"]]


# ----------------------------------------------------------------------------- the committed cases
CH2 = [(3, T7)]
CH13 = [(3, TS)]
PT1 = pulse_req("pulses", TA, (), F(3, 8), "whole-notes", (0, 288000), at(1, 1))
PT1C = dict(PT1, operation="pulse-count")
PT2 = pulse_req("pulses", TA, CH2, F(3, 8), "whole-notes", (0, 330000), at(1, 1))
PT13 = pulse_req("pulses", TR, CH13, F(3, 8), "whole-notes", (-86400, 260000), at(1, 1))
PX2 = pulse_req("pulses", TA, (), F(1, 2), "frames", (0, 2), {"frame": "0"}, assign="nearest-frame")
CL4 = pulse_req("pulses", TA, (), F(1, 2), "frames", (-96000000, -95999999), None, assign="nearest-frame")
CU2 = pulse_req("pulses", TA, (), 1, "bars", (96959904000, 96960000001), at(1, 1), assign="nearest-frame")
GV1 = req("resolve", TR, CH13, points=[coord(0, 1), coord(0, 4, F(1, 2)), coord(3, 1), coord(3, 3, F(1, 2)),
                                         coord(4, 1)])
PV15 = pulse_req("pulses", TA, (), F(3, 8), "whole-notes", (0, 144000), at(1010001, 1), assign="sometime")
PV21 = pulse_req("pulses", TA, (), 1, "bars", (-96000001, 96960000001), at(1, 1))
PV23 = pulse_req("pulses", TA, (), F(1, 10 ** 30), "frames", (0, 10 ** 9), at(1, 1))
PV24 = pulse_req("pulses", TA, (), 1, "frames", (0, 10001), at(1, 1))
PV25 = pulse_req("pulses", TQ[0], [(i + 1, t) for i, t in enumerate(TQ) if i], 100000, "bars", (0, 2), at(1, 1))
PG1 = dict(PT1, version="0.7")


def count_of(r, a, b, assign):
    mp = mp_of(r)
    amount, unit = M7.cycle_of(VERSION, r["cycleLength"], "cycleLength")
    lo, hi = M7.interval_map(mp, a, b, assign)
    _, _, _, k0, k1 = lattice(mp, amount, unit, M7.anchor_of(VERSION, r, mp), lo, hi)
    return k1 - k0


def with_window(r, a, b, assign=None, op=None):
    out = dict(r, window={"firstFrame": str(a), "endFrameExclusive": str(b)})
    if assign:
        out["assign"] = assign
    if op:
        out["operation"] = op
    return out


def gate():
    """The numbers the design states (section 12), re-derived by the model before anything is written."""
    d = answer(PT1)
    assert times(d) == [F(36000 * k) for k in range(8)] and cycles(d) == list(range(8)), d
    assert coords(d)[3] == (2, 1, F(1, 2)) and coords(d)[2] == (1, 4, F(0))
    assert d["window"] == {"firstFrame": "0", "endFrameExclusive": "288000", "frameCount": "288000"}
    assert [count_of(PT1, a, b, "time") for a, b in ((0, 72000), (72000, 144000), (144000, 288000), (0, 288000))] \
        == [2, 2, 4, 8]
    d = answer(PT2)
    assert len(d["positions"]) == 9 and times(d)[5:] == [F(180000), F(224000), F(272000), F(320000)]
    assert coords(d)[6:] == [(3, 2, F(0)), (3, 3, F(1, 3)), (4, 1, F(1, 2))] and times(d)[6] - times(d)[5] == 44000
    d = answer(PT13)
    assert cycles(d) == list(range(-2, 9))
    assert times(d) == [F(x) for x in (-64800, -32400, 0, 32400, 64800, 97200, 129600, 162000)] + [
        F(194373) + F(3, 89), F(226732) + F(52, 89), F(259092) + F(12, 89)]
    assert coords(d)[:3] == [(0, 2, F(0)), (0, 3, F(1, 2)), (1, 1, F(0))]
    assert coords(d)[7] == (2, 4, F(1, 2))
    assert coords(d)[8:] == [(3, 2, F(0)), (3, 3, F(1, 3)), (4, 1, F(1, 2))]
    t = answer(dict(PX2, assign="time"))
    assert cycles(t) == [0, 1, 2, 3] and [p["frames"] for p in t["positions"]] == [["0"], ["0", "1"], ["1"], ["1", "2"]]
    d = answer(PX2)
    assert cycles(d) == [-1, 0, 1, 2] and times(d) == [F(-1, 2), F(0), F(1, 2), F(1)]
    assert [p["nearestFrame"] for p in d["positions"]] == ["0", "0", "1", "1"]
    assert coords(d)[0] == (0, 4, F(47999, 48000))
    d = answer(CL4)
    assert cycles(d) == [-192000000] and times(d) == [F(-96000000)] and coords(d) == [(-999, 1, F(0))]
    assert cycles(answer(with_window(CL4, -96000000, -95999999, "time"))) == [-192000000, -191999999]
    d = answer(CU2)
    assert cycles(d) == [1009999] and times(d) == [F(96959904000)] and coords(d) == [(1010000, 1, F(0))]
    assert count_of(CU2, 96959904000, 96960000001, "nearest-frame") == 1
    assert count_of(CL4, -96000000, -95999999, "nearest-frame") == 1
    half = pulse_req("pulses", TA, (), F(1, 2), "frames", (0, 1), at(1, 1))
    assert count_of(half, 96960000000, 96960000001, "nearest-frame") == 1      # CU3
    assert count_of(half, 96959999999, 96960000000, "time") == 2                # CU4
    assert count_of(half, 96960000000, 96960000000, "time") == 0                # CU5
    assert answer(with_window(half, -96000001, 0))["code"] == "limit-exceeded"  # CL5
    assert answer(with_window(half, 0, 96960000001))["field"] == "window.endFrameExclusive"   # CU6
    one = pulse_req("pulses", TA, (), 1, "frames", (0, 10000), at(1, 1))
    assert len(answer(one)["positions"]) == 10000                               # PC1
    assert count_of(with_window(one, 0, 10001), 0, 10001, "time") == 10001      # PC2
    assert answer(with_window(one, 0, 96960000000, op="pulse-count"))["count"] == "96960000000"
    assert count_of(PV23, 0, 10 ** 9, "time") == 10 ** 39 > D127                # PC3
    assert answer(with_window(PV23, 0, 10 ** 9, op="pulse-count"))["code"] == "unrepresentable-value"
    assert answer(PV24)["limit"] == {"name": "pulses", "value": "10000"} and "field" not in answer(PV24)
    assert answer(dict(PV24, operation="pulse-count"))["count"] == "10001"
    mp = mp_of(PV25)
    assert mp.time_of("bars", 100000) == mp.start(100001) and not M5.fits(M7.position_at(mp, mp.start(100001)))
    assert answer(dict(PV25, operation="pulse-count"))["count"] == "2"
    assert answer(PV25)["code"] == "unrepresentable-value" and answer(PV25)["field"] == "window"
    assert answer(PV15)["field"] == "anchor.coordinate.bar" and answer(PV21)["field"] == "window.firstFrame"
    resolved = [exact_time_of(p) for p in derive_at_0_7(GV1)["points"]]
    assert resolved == [F(-86400), F(-10800), F(172800), F(232125) + F(75, 89), F(248305) + F(55, 89)]
    # Four cases the design lists beside the committed ones, over the same machinery.
    seconds = answer(pulse_req("pulses", TA, CH2, F(3, 4), "seconds", (0, 330000), at(1, 1)))
    assert len(seconds["positions"]) == 10 and times(seconds)[6:] == [F(x) for x in (216000, 252000, 288000, 324000)]
    bars = answer(pulse_req("pulses", TA, [(3, TL5("120", "quarter", 7, 8, [2, 2, 3], 48000))], F(1, 2), "bars",
                            (0, 300000), at(1, 1)))
    assert times(bars) == [F(x) for x in (0, 48000, 96000, 144000, 192000, 234000, 276000)]
    pre = answer(pulse_req("pulses", TA, (), F(3, 8), "whole-notes", (-96000, 0), at(1, 1)))
    assert cycles(pre) == [-2, -1] and times(pre) == [F(-72000), F(-36000)]
    # Tiling and the count against the list, both rules, over random window triples.
    rnd = random.Random(0x261210)
    for r in (PT1, PT2, PX2, PT13, pulse_req("pulses", TA, CH2, F(5, 7), "spans", (0, 1), at(1, 1))):
        for assign in ("time", "nearest-frame"):
            for _ in range(60):
                x, y, z = sorted(rnd.randint(-90000, 330000) for _ in range(3))
                left, right, whole = (count_of(r, p, q, assign) for p, q in ((x, y), (y, z), (x, z)))
                assert left + right == whole, (x, y, z, assign)
                if whole <= PULSES_LIMIT:
                    assert len(answer(with_window(r, x, z, assign))["positions"]) == whole
    # Every pulse is an unphase point of the anchor.
    for r in (PT1, PT2, PT13, PX2, CL4, CU2):
        unphase_check(r, answer(r))


# ----------------------------------------------------------------------------- fixtures
def add(folder, name, description, request, expected):
    assert (folder, name) not in _names, name
    _names.add((folder, name))
    assert description.isascii() and name.isascii(), name
    assert folder == "raw" or expected["kind"] != "error", (name, expected)
    assert folder != "raw" or expected["kind"] == "error", (name, expected)
    FIXTURES.append({"folder": folder, "name": name, "description": description, "request": request,
                     "expected": expected})


def success(name, description, r, expected=None):
    add("ops", name, description, r, expected if expected is not None else answer(r))


def refusal(name, description, r, expected=None):
    add("raw", name, description, r, expected if expected is not None else answer(r))


def build_all():
    success("pulses-3-8-whole-notes-from-bar-1-one-tempo",
            "120 BPM, 4/4 grouped 1+1+1+1, 48 kHz: a whole note is 96,000 frames and a pulse every 3/8 of one is 36,000 frames. Window [0, 288,000) holds eight pulses (cycle 0 to 7); the fourth (108,000) is past the bar line of bar 2, in the middle of span 1.",
            PT1)
    success("pulse-count-3-8-whole-notes-from-bar-1-one-tempo",
            "The same train and window asked as pulse-count: 8 (the windows [0, 72,000), [72,000, 144,000) and [144,000, 288,000) count 2, 2 and 4).",
            PT1C)
    # PT2 and PT13 (a tempo and meter change; a ratio tempo with pre-roll and a change) are run-time tests only
    # (test-data budget): crates/timetravel-engine/tests/pulses.rs, with literal rows, and the gate above.
    success("pulses-two-pulses-in-one-sample-nearest-frame",
            "A cycle of 1/2 frame from frame 0, window [0, 2) assigned by nearest frame: cycle -1 (-1/2, in bar 0) to cycle 2 (1); cycles -1 and 0 share nearest frame 0 and cycles 1 and 2 share nearest frame 1, and the four stay four positions with their own cycle indices.",
            PX2)
    success("pulses-clamp-at-the-start-nearest-frame-keeps-one",
            "A cycle of 1/2 frame, window [-96,000,000, -95,999,999) by nearest frame, no anchor member (bar 1, span 1, 0): one pulse, cycle -192,000,000 at the start of bar -999. The pulse at -96,000,000.5 has nearest frame -96,000,000 but is before the timeline, so the half-frame shift does not bring it in.",
            CL4)
    success("pulses-clamp-at-the-end-nearest-frame-keeps-one",
            "A cycle of 1 bar, window [96,959,904,000, 96,960,000,001) by nearest frame: one pulse, cycle 1,009,999 at the start of bar 1,010,000. The pulse at the end of the timeline (cycle 1,010,000, nearest frame 96,960,000,000) does not exist.",
            CU2)
    # GV1 (resolve over the PT13 map at 0.8) is a run-time test only (test-data budget):
    # pulses.rs gv1_resolve_at_0_8_keeps_ratio_tempo_pre_roll_and_changes, and the gate above.
    refusal("pulses-anchor-bar-above-the-limit-is-judged-before-assign",
            "A coordinate anchor in bar 1,010,001 and an assign that is not allowed: the bar limit is judged first (limit-exceeded bar-number at anchor.coordinate.bar).",
            PV15)
    refusal("pulses-first-frame-below-the-floor-before-the-end",
            "A first frame of -96,000,001 and an end of 96,960,000,001: the start is judged before the end (limit-exceeded pre-roll-bars at window.firstFrame).",
            PV21)
    refusal("pulses-count-above-the-exact-bound-before-the-limit",
            "A cycle of 1/10^30 frames over [0, 10^9): the count is 10^39, above 2^127 - 1, so it is judged before the 10,000 limit (unrepresentable-value at window).",
            PV23)
    refusal("pulses-over-10000-is-refused-and-names-the-count",
            "A cycle of 1 frame over [0, 10,001): 10,001 pulses, above the limit of 10,000 (limit-exceeded pulses, no field, the suggestion names the count and pulse-count, which answers 10001).",
            PV24)
    refusal("pulses-unwritable-pulse-is-refused-where-the-count-answers",
            "The four coprime 12-digit tempos, 100,000 bars, window [0, 2): pulse 1 is the start of bar 100,001, whose denominator is above 2^127 - 1, so pulses is refused (unrepresentable-value at window) where pulse-count answers 2.",
            PV25)
    refusal("pulses-named-at-0-7-is-an-unknown-operation",
            "pulses at version 0.7: the operation is not in the set of 0.7, so the answer is the one any other unknown name gets (invalid-field allowed-value at operation, naming the ten operations of 0.7).",
            PG1, G.error("0.7", "invalid-field", field="operation", rule="allowed-value",
                         message="Operation must be one of grid, resolve, reexpress, locate, offset, phase, "
                                 "unphase, coincidence, window or count."))
    probe_at_0_8 = G5.grid_text("0.8", "400/3")
    assert sha256(G.compact(probe_at_0_8).encode("utf-8")) == "33159495f545b26ac80aa40cf568b6f56cc70732e3c68f4fce50546bf9d84deb"
    # Test-data budget: the 0.8 result of the 400/3 probe is not committed; it is the committed 0.7 fixture
    # with the version written back (the engine's replay_0_8.rs compares it at run time). Checked here from
    # the model.
    committed_0_7 = json.loads((ROOT / "fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json")
                               .read_text(encoding="utf-8"))
    assert committed_0_7["request"] == dict(probe_at_0_8, version="0.7")
    assert derive_at_0_7(probe_at_0_8) == dict(committed_0_7["expected"], version=VERSION)
    name = "version-0-7-original-probe-at-0-8"
    description = "The exact request of contract-0.6/raw/version-0-7-is-unsupported as it was written from contract 0.7 until contract 0.8 (before it was retargeted to 0.9): a one-bar grid at 120 BPM, 4/4, 48 kHz with no divisions that names 0.8. The 0.7 build refused it as an unsupported version; the 0.8 build answers it with the 0.7 answer and the version 0.8."
    r = G.request(None, TA, "0.8", startBar=1, barCount=1, divisions=[])
    assert sha256(G.compact(r).encode("utf-8")) == "87a0bf6a83acda1aed27f81a7c8d66b98069a75b1b27b7f274ea49b9ea3a8084"
    expected = derive_at_0_7(r)
    assert expected["kind"] == "grid-result" and expected["version"] == VERSION
    add("grid", name, description, r, expected)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def render(f):
    return (G.result_text(f) if f["folder"] != "raw" else G.raw_text(f)).encode("utf-8")


SCRIPTS = ("model.py", "model_0_5.py", "model_0_6.py", "model_0_7.py", "generate_fixtures.py",
           "generate_fixtures_0_5.py", "generate_fixtures_0_8.py")


def main():
    gate()
    print("gate: the numbers of section 12 re-derived, tiling and the unphase cross-check hold")
    build_all()
    written = {}
    for f in FIXTURES:
        path = f"{OUT}/{f['folder']}/{f['name']}.json"
        data = render(f)
        (ROOT / path).parent.mkdir(parents=True, exist_ok=True)
        (ROOT / path).write_bytes(data)
        written[path] = data
    lines = {f"fixtures/derivation/{s}": sha256((HERE / s).read_bytes()) for s in SCRIPTS}
    lines.update({path: sha256(data) for path, data in written.items()})
    (HERE / "MANIFEST-0.8.sha256").write_text("".join(f"{h}  {p}\n" for p, h in sorted(lines.items())),
                                              encoding="utf-8")
    counts = {}
    for f in FIXTURES:
        counts[f["folder"]] = counts.get(f["folder"], 0) + 1
    print("fixtures:", dict(sorted(counts.items())), "total", len(FIXTURES))
    print("bytes:", sum(len(d) for d in written.values()))
    for path, data in sorted(written.items(), key=lambda kv: -len(kv[1]))[:6]:
        print("  largest", len(data), path)


if __name__ == "__main__":
    main()
