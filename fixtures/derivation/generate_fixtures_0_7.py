"""Derive the TimeTravel 0.7 fixtures (tempo and meter maps) from the independent exact model.

    python3 fixtures/derivation/generate_fixtures_0_7.py

Writes (relative to the repository root, and nowhere else) the files of `fixtures/contract-0.7/` (`grid/`,
`ops/` and `raw/`, and the file `changes-probes-expected.tsv`) and `fixtures/derivation/MANIFEST-0.7.sha256`
(SHA-256 of the scripts and of every file of `fixtures/contract-0.7/`). It reads, and never writes, the frozen
records under `fixtures/compat/`, and it never touches an earlier manifest or any fixture of an earlier
contract. The two files of `probe_results_0_7.py` are left as they are.

Every request value and every expected document is computed by `model_0_7.py` (and the models it extends):
exact `Fraction` arithmetic, never typed by hand and never taken from the engine. The only literals are the
prose of the descriptions and the error messages of the contract. Before it writes anything it runs the two
gates of `model_0_7.py`: the 200 recorded 0.6 results, and every number of section 2 of the proposal.

Standard library only; not run by scripts/check.sh.
"""
import hashlib
import json
import sys
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import generate_fixtures as G  # noqa: E402  (request, raw_text, result_text, compact)
import model as M  # noqa: E402
import model_0_6 as M6  # noqa: E402
import model_0_7 as M7  # noqa: E402
from model import fl, ce, fr, dur  # noqa: E402
from model_0_5 import TL5  # noqa: E402

ROOT = HERE.parents[1]
OUT = "fixtures/contract-0.7"
VERSION = "0.7"
LAST = M7.LAST_BAR

# ----------------------------------------------------------------------------- timelines
TA = TL5("120", "quarter", 4, 4, [1, 1, 1, 1], 48000)         # a beat is 24,000 frames, a bar 96,000
T1 = TL5("140", "quarter", 4, 4, [2, 2], 48000)                # the worked example, bars 1 and 2
T2 = TL5("90", "quarter", 7, 8, [3, 2, 2], 48000)              # the worked example, from bar 3
TB = TL5("128", "quarter", 4, 4, [1, 1, 1, 1], 44100)          # bar 2 starts at frame 82,687 + 1/2
TC = TL5("100", "quarter", 3, 4, [1, 1, 1], 44100)
TR = TL5("400/3", "quarter", 4, 4, [1, 1, 1, 1], 48000)        # a ratio tempo
TP = TL5("90", "quarter", 3, 4, [1, 1, 1], 48000)

FIXTURES = []
_names = set()


def add(folder, name, description, req, expected):
    assert (folder, name) not in _names, name
    _names.add((folder, name))
    assert description.isascii() and name.isascii(), name
    assert folder == "raw" or "kind" in expected and expected["kind"] != "error", (name, expected)
    assert folder != "raw" or expected["kind"] == "error", (name, expected)
    FIXTURES.append({"folder": folder, "name": name, "description": description, "request": req,
                     "expected": expected})


def entry(bar, tl):
    t = tl.json()
    return {"at": {"bar": bar}, "tempo": t["tempo"], "meter": t["meter"], "beatGrouping": t["beatGrouping"]}


def req(op, tl, changes=None, version=VERSION, **fields):
    r = G.request(op, tl, version, **fields)
    if changes is not None:
        r["changes"] = [e if isinstance(e, dict) else entry(*e) for e in changes]
    return r


def coord(b, s, f=0):
    return {"bar": b, "span": s, "fraction": fr(F(f))}


def win(a, b, divs, assign=None, rounding=False):
    fields = {"window": {"firstFrame": str(a), "endFrameExclusive": str(b)}, "divisions": list(divs)}
    if assign:
        fields["assign"] = assign
    if rounding:
        fields["frameRounding"] = "nearest"
    return fields


def amount(n, d=1):
    return fr(F(n, d))


def item(origin, n, unit, d=1):
    return {"from": coord(*origin), "by": {"amount": amount(n, d), "unit": unit}}


def derive(r):
    return M7.answer(json.loads(json.dumps(r)))


def result(folder, name, description, op, tl, changes, **fields):
    r = req(op, tl, changes, **fields)
    add(folder, name, description, r, derive(r))


def raw(name, description, r):
    """A refusal: `r` is a request document or, for text a document cannot hold, the request text itself."""
    parsed = json.loads(r) if isinstance(r, str) else r
    add("raw", name, description, r, M7.answer(parsed))


def mp_of(r):
    parsed = json.loads(json.dumps(r))
    return M7.build_map(parsed, M7.validate_changes(parsed["version"], parsed, parsed.get("operation", "grid")))


# ----------------------------------------------------------------------------- cross-checks of the model
def brute_ticks(mp, divs, lo, hi):
    """Every tick of every bar around [lo, hi), filtered by exact time (no clipping): the brute force the
    window and count code is checked against."""
    out = set()
    for b in range(mp.bar_of(lo) - 1, mp.last_bar_below(hi) + 2):
        g = mp.seg_of_bar(b)
        for sp in range(g.tl.n):
            for d in set(divs):
                if d <= g.tl.L[sp]:
                    for j in range(d):
                        if lo <= mp.time(b, sp + 1, F(j, d)) < hi:
                            out.add((b, sp + 1, F(j, d)))
    return out


def check_window(r):
    """For a small window request, the clipped enumeration, the count and the brute force agree."""
    mp = mp_of(r)
    w = r["window"]
    lo, hi = M7.interval_map(mp, int(w["firstFrame"]), int(w["endFrameExclusive"]), r.get("assign", "time"))
    divs = r["divisions"]
    clipped = {(b, s, x) for b, s, x, _ in M7.window_ticks_map(mp, divs, lo, hi)}
    assert clipped == brute_ticks(mp, divs, lo, hi), r
    assert M7.count_ticks_map(mp, divs, lo, hi) == len(clipped)


# ============================================================================= the worked example (section 2)
WORKED = [(3, T2)]


def build_worked():
    def worked(name, description, op, **fields):
        result("ops", "worked-" + name, description, op, T1, WORKED, **fields)

    result("grid", "worked-grid-bars-1-to-5-no-divisions",
           "The worked example: bars 1 and 2 at 140 BPM, 4/4, grouped 2+2, 48 kHz (a bar is 576,000/7 = 82,285 5/7 frames, a group 41,142 6/7); from bar 3 at 90 BPM, 7/8 grouped 3+2+2 (a bar is 112,000 frames, groups 48,000, 32,000, 32,000). Bar 3 starts at 1,152,000/7 = frame 164,571 with remainder 3/7, bar 4 at 1,936,000/7 and bar 5 at 2,720,000/7.",
           None, T1, WORKED, startBar=1, barCount=5, divisions=[])
    worked("resolve-bar-3-span-2-half-the-join-and-bar-0",
           "Bar 3 span 2 at 1/2 is 1,600,000/7 = frame 228,571 remainder 3/7; the join, bar 3 span 1 at 0, is frame 164,571 remainder 3/7 (a remainder, not a whole frame); bar 0 (pre-roll, laid out with the first segment) starts at -576,000/7 = frame -82,286 remainder 2/7.",
           "resolve", points=[coord(3, 2, F(1, 2)), coord(3, 1), coord(0, 1)])
    worked("resolve-bar-starts-4-and-5",
           "The starts of bars 4 and 5 are exact sums: 1,936,000/7 = 276,571 3/7 and 2,720,000/7 = 388,571 3/7.",
           "resolve", points=[coord(4, 1), coord(5, 1)])
    worked("locate-frame-before-the-join",
           "Frame 164,571 is 3/7 of a frame before the join: bar 2, span 2, at 95,999/96,000 of the span.",
           "locate", times=[{"frame": "164571"}])
    worked("locate-frame-after-the-join",
           "Frame 164,572 is 4/7 of a frame after the join: bar 3, span 1, at 1/84,000 of the span.",
           "locate", times=[{"frame": "164572"}])
    worked("offset-one-bar-from-bar-2-span-1-half",
           "+1 bars from bar 2 span 1 at 1/2 (1/4 of a bar into bar 2) is 1/4 of a bar into bar 3: bar 3, span 1, fraction 7/12, a duration of 628,000/7 frames, not one bar of the first segment and not one bar of the second.",
           "offset", items=[item((2, 1, F(1, 2)), 1, "bars")])
    worked("offset-two-spans-from-bar-2-span-2-half",
           "+2 spans from bar 2 span 2 at 1/2 (span count 3.5 to 5.5; bar 3 starts at count 4 and has three spans): bar 3, span 2, fraction 1/2.",
           "offset", items=[item((2, 2, F(1, 2)), 2, "spans")])
    worked("offset-one-whole-note-from-bar-2-span-2-half",
           "+1 whole-notes from bar 2 span 2 at 1/2 (frame 144,000): 1/4 whole note is left in the first segment (144,000/7 frames) and 3/4 of the 128,000-frame whole note of the second is 96,000 frames: frame 1,824,000/7, bar 3, span 3, fraction 1/2.",
           "offset", items=[item((2, 2, F(1, 2)), 1, "whole-notes")])
    worked("offset-48000-frames-and-one-second",
           "+48,000 frames and +1 seconds are plain elapsed time, whatever the map does: from bar 2 span 2 at 1/2 (frame 144,000) both reach frame 192,000, in bar 3.",
           "offset", items=[item((2, 2, F(1, 2)), 48000, "frames"), item((2, 2, F(1, 2)), 1, "seconds")])
    worked("phase-two-bars-at-bar-4",
           "Cycles of 2 bars from bar 1: bar 4 is three bars on, cycle 1 phase 1/2, bar 3 is cycle 1 phase 0 and bar 5 is cycle 2 phase 0. Reading the elapsed time with the first segment's bar length would say 49/72, which is wrong for the music. No cycleFrames: a cycle in bars has no constant length in frames.",
           "phase", cycleLength=dur(2, "bars"),
           points=[{"coordinate": coord(4, 1)}, {"coordinate": coord(3, 1)}, {"coordinate": coord(5, 1)}])
    worked("unphase-two-bars-cycle-1-half",
           "Unphase of cycle 1 at phase 1/2 in 2-bar cycles returns bar 4 exactly (the inverse of the phase fixture); cycle 0 phase 1/2 is bar 2 and cycle 2 phase 0 is bar 5.",
           "unphase", cycleLength=dur(2, "bars"), items=[{"cycle": "1", "phase": amount(1, 2)},
                                                          {"cycle": "0", "phase": amount(1, 2)},
                                                          {"cycle": "2", "phase": amount(0)}])
    worked("coincidence-3-and-4-bars-count-2",
           "Cycles of 3 and 4 bars from bar 1 meet every 12 bars (periodBars 12): the points are bar 1 and bar 13 = 8,992,000/7 = frame 1,284,571 remainder 3/7.",
           "coincidence", cycleLengths=[dur(3, "bars"), dur(4, "bars")], count=2)
    raw("worked-unit-mix-bars-with-seconds",
        "With changes a coincidence request must use one class of unit: bars with seconds is a unit-mix at the second cycle length, even though the 0.6 contract accepted the mix.",
        req("coincidence", T1, WORKED, cycleLengths=[dur(1, "bars"), dur(1, "seconds")], count=2))
    window_args = (140000, 190000)
    worked("window-140000-190000-division-2",
           "Division 2 over frames [140,000, 190,000): three ticks: bar 2 span 2 at 1/2 (frame 144,000), the join (bar 3 span 1 at 0, 164,571 3/7) and bar 3 span 1 at 1/2 (188,571 3/7).",
           "window", **win(*window_args, [2]))
    for assign in ("time", "nearest-frame"):
        for side, (a, b) in (("left", (140000, 165000)), ("right", (165000, 190000))):
            worked(f"window-tiling-{assign}-{side}",
                   f"Assign {assign}, division 2, frames [{a:,}, {b:,}): the two tiling windows share the bound 165,000 and together hold the three ticks of the 140,000 to 190,000 window, once each; the join belongs to the left window.",
                   "window", **win(a, b, [2], assign))
    worked("count-0-388572-division-40000-two-runs",
           "Division 40,000 over frames [0, 388,572) holds 240,001 ticks (above the 200,000 position limit: count has no position cap). In the first segment a span is 41,142 6/7 frames, so the division is available; in the second spans 2 and 3 are 32,000 frames (a step of 4/5 frame), so it is not: a run from bar 3 to bar 4 for each (the window touches only span 1 of bar 5).",
           "count", **win(0, 388572, [40000]))
    for f in FIXTURES:
        if f["request"].get("operation") in ("window", "count") and f["name"].startswith("worked-window"):
            check_window(f["request"])


# ============================================================================= joins, pre-roll, span counts
def build_joins():
    for name, description, frame in (
            ("locate-quantized-just-before-the-join-snaps-to-the-first-tick-of-bar-3",
             "Division 2, frame 164,571 (3/7 of a frame before the join): the nearest tick is the join, the first tick of bar 3, not the last tick of bar 2 (frame 144,000).", "164571"),
            ("locate-quantized-just-after-the-join-snaps-to-the-first-tick-of-bar-3",
             "Division 2, frame 164,572 (4/7 of a frame after the join): the nearest tick is still the join.", "164572")):
        result("ops", name, description, "locate", T1, WORKED, times=[{"frame": frame}], divisions=[2])
    result("ops", "locate-quantized-tie-across-the-join-takes-the-later-tick",
           "Division 2, frame 154,285 5/7 (1,080,000/7), exactly halfway between the last tick of bar 2 (frame 144,000) and the join (164,571 3/7): the later tick, the join, is chosen.",
           "locate", T1, WORKED, times=[{"frame": "154285", "remainder": fr(F(5, 7))}], divisions=[2])
    small = TL5("60", "quarter", 2, 4, [1, 1], 8)
    small2 = TL5("120", "quarter", 3, 4, [1, 1, 1], 8)
    result("grid", "grid-across-a-join-small-bars-with-a-division",
           "8 Hz: bar 1 at 60 BPM in 2/4 is 16 frames (beats of 8), from bar 2 120 BPM in 3/4 is 12 frames (beats of 4). Division 1 lists five ticks, two before and three after the join at frame 16.",
           None, small, [(2, small2)], startBar=1, barCount=2, divisions=[1])
    result("grid", "grid-across-a-join-the-worked-bars-2-and-3",
           "Bars 2 and 3 of the worked example, no divisions: bar 2 ends where bar 3 starts, at 1,152,000/7 = frame 164,571 remainder 3/7, with no gap and no overlap.",
           None, T1, WORKED, startBar=2, barCount=2, divisions=[])
    for k, (a, b) in enumerate(((82687, 82688), (82688, 82689))):
        result("ops", f"window-nearest-frame-at-the-join-{'before' if k == 0 else 'after'}-the-half-frame",
               f"128 BPM, 44.1 kHz; bar 2 starts at frame 82,687 + 1/2 and a 100 BPM 3/4 segment starts there. Assign nearest-frame, division 1, frames [{a:,}, {b:,}): "
               + ("the join's nearest frame is 82,688, so this window is empty." if k == 0 else
                  "the join (bar 2 span 1 at 0) is in this window and in no other."),
               "window", TB, [(2, TC)], **win(a, b, [1], "nearest-frame"))
        check_window(FIXTURES[-1]["request"])
    result("ops", "window-time-at-the-join-takes-the-floor-frame",
           "The same map by exact time (assign time), frames [82,687, 82,688): the join at 82,687 + 1/2 is in the bin of its floor frame, the first window, never the second.",
           "window", TB, [(2, TC)], **win(82687, 82688, [1], "time"))


def build_preroll():
    changes = [(2, TP)]
    result("ops", "pre-roll-with-a-later-change-window-across-zero",
           "120 BPM 4/4 before a change at bar 2 to 90 BPM 3/4: bar 1 and every pre-roll bar keep the first definition (96,000-frame bars). Division 2 over frames [-30,000, 30,000): the ticks before and after frame 0.",
           "window", TA, changes, **win(-30000, 30000, [2]))
    check_window(FIXTURES[-1]["request"])
    result("ops", "pre-roll-with-a-later-change-resolve-bar-minus-1",
           "The start of bar -1 is frame -192,000: a change at bar 2 does not touch the pre-roll.",
           "resolve", TA, changes, points=[coord(-1, 1)])
    result("ops", "pre-roll-with-a-later-change-resolve-bar-0",
           "The start of bar 0 is frame -96,000, the end of bar 0 is frame 0 and bar 2 starts at frame 96,000 where the 3/4 segment begins (bar 3 starts at 96,000 + 86,400 frames at 90 BPM).",
           "resolve", TA, changes, points=[coord(0, 1), coord(2, 1), coord(3, 1)])
    sc = [(3, T2)]
    r = req("resolve", T1, sc, points=[coord(2, 3)])
    raw("span-count-differs-per-bar-span-3-is-refused-in-bar-2",
        "Bars 1 and 2 have two spans (grouping 2+2 is [2, 2]): span 3 of bar 2 is out of range at points[0].span.", r)
    result("ops", "span-count-differs-per-bar-span-3-is-accepted-in-bar-3",
           "Bar 3 has three spans (7/8 grouped 3+2+2): span 3 of bar 3 is the span starting at 1,152,000/7 + 80,000 frames.",
           "resolve", T1, sc, points=[coord(3, 3)])


# ============================================================================= the refusal table (3.1)
GRID = dict(startBar=1, barCount=1, divisions=[])
E2 = entry(2, T2)


def raw_grid(name, description, changes_json, base=TA):
    """A grid request whose `changes` value is the given JSON text, so any shape can be written."""
    r = req(None, base, None, **GRID)
    text = G.compact(r)[:-1] + ',"changes":' + changes_json + "}"
    raw(name, description, text)


def build_refusals():
    for op, fields in (("grid", dict(GRID)), ("resolve", {"points": [coord(1, 1)]}),
                       ("window", win(0, 10, [1]))):
        r = req(op if op != "grid" else None, TA, [(2, T2)], version="0.6", **fields)
        raw(f"changes-at-0-6-is-an-unknown-field-{op}",
            f"A {op} request that names 0.6 and carries changes: changes is an unknown field at 0.6, exactly as it was before 0.7.", r)
    entries = ",".join(
        G.compact(entry(2 + i, TL5("60", "whole", 1, 1, [1], 1) if i % 2 else TL5("120", "whole", 1, 1, [1], 1)))
        for i in range(256))
    ok = req("resolve", TL5("60", "whole", 1, 1, [1], 1), None, points=[coord(257, 1)])
    ok["changes"] = json.loads("[" + entries + "]")
    add("ops", "changes-256-entries-are-accepted",
        "Exactly 256 changes, at bars 2 to 257 alternating between 120 and 60 whole notes a minute (bars of 1/2 frame and 1 frame at 1 Hz): the limit is inclusive. Bar 257 starts at the exact sum of 128 bars of each length.",
        ok, derive(ok))
    over = json.loads(G.compact(req("resolve", TA, None, points=[coord(1, 1)])))
    text = G.compact(over)[:-1] + ',"changes":[' + ",".join(["0"] * 257) + "]}"
    raw("changes-257-entries-are-refused-before-any-is-read",
        "257 entries (here the number 0 each, not even objects) are limit-exceeded changes-per-request at changes: the count is judged as supplied, before any entry is read.", text)
    result("ops", "changes-at-bar-2-is-accepted",
           "The lowest bar a change may start at: the second segment starts at bar 2 (frame 96,000).",
           "resolve", TA, [(2, T2)], points=[coord(2, 1), coord(3, 1)])
    for name, bar, text in (("1", 1, "bar 1 (the request's own tempo holds from the start of time through bar 1)"),
                            ("0", 0, "bar 0"), ("minus-1", -1, "a negative bar")):
        raw(f"changes-at-bar-{name}-is-refused",
            f"at.bar {bar} ({text}) is below 2: invalid-field allowed-range at changes[0].at.bar.",
            req("resolve", TA, [{**E2, "at": {"bar": bar}}], points=[coord(1, 1)]))
    raw("changes-at-bar-1010001-is-refused",
        "at.bar 1,010,001 is above the last bar a coordinate may name: limit-exceeded bar-number at changes[0].at.bar.",
        req("resolve", TA, [{**E2, "at": {"bar": LAST + 1}}], points=[coord(1, 1)]))
    raw("changes-bars-in-descending-order",
        "The second entry starts at bar 3 after an entry at bar 5: invalid-field change-order at changes[1].at.bar.",
        req("resolve", TA, [{**E2, "at": {"bar": 5}}, {**E2, "at": {"bar": 3}}], points=[coord(1, 1)]))
    raw("changes-bar-repeated",
        "Two entries at bar 4: an entry must start after the one before it, change-order at changes[1].at.bar.",
        req("resolve", TA, [{**E2, "at": {"bar": 4}}, {**E2, "at": {"bar": 4}}], points=[coord(1, 1)]))
    for member in ("at", "tempo", "meter", "beatGrouping"):
        e = {k: v for k, v in E2.items() if k != member}
        raw(f"changes-entry-without-{member.lower() if member != 'beatGrouping' else 'beat-grouping'}",
            f"The entry has no {member}: invalid-field required at changes[0].{member}.",
            req(None, TA, [e], **GRID))
    raw("changes-entry-without-at-bar",
        "at is an object without bar: invalid-field required at changes[0].at.bar.",
        req(None, TA, [{**E2, "at": {}}], **GRID))
    raw("changes-unknown-member-sample-rate",
        "An entry cannot change the sample rate (one per request): sampleRate is an unknown field at changes[0].sampleRate.",
        req("resolve", TA, [{**E2, "sampleRate": 44100}], points=[coord(1, 1)]))
    raw("changes-unknown-member-in-at",
        "at holds only bar (a later version may add span and fraction): span is an unknown field at changes[0].at.span.",
        req("resolve", TA, [{**E2, "at": {"bar": 3, "span": 1}}], points=[coord(1, 1)]))
    raw_grid("changes-not-a-list", "changes is an object: invalid-field wrong-type at changes.", "{}")
    raw_grid("changes-entry-not-an-object", "The first entry is a number: wrong-type at changes[0].", "[5]")
    raw("changes-at-not-an-object", "at is a number: wrong-type at changes[0].at.",
        req(None, TA, [{**E2, "at": 3}], **GRID))
    raw("changes-at-bar-is-text", "at.bar is text: wrong-type at changes[0].at.bar.",
        req(None, TA, [{**E2, "at": {"bar": "3"}}], **GRID))
    text = G.compact(req(None, TA, None, **GRID))[:-1] + ',"changes":[{"at":{"bar":2.0},' + G.compact(E2)[len('{"at":{"bar":2},'):] + "]}"
    raw("changes-at-bar-written-with-a-decimal-point",
        "at.bar written as 2.0 fails whatever its value, as every whole number does: invalid-field whole-number at changes[0].at.bar.", text)
    raw("changes-tempo-zero-at-the-second-entry",
        "The second entry's tempo is 0: greater-than-zero at changes[1].tempo.value (the same rule as the top-level tempo).",
        req(None, TA, [entry(2, T2), {**entry(3, T2), "tempo": {"value": "0", "note": "quarter"}}], **GRID))
    raw("changes-tempo-ratio-denominator-zero",
        "A ratio tempo 5/0 in an entry: tempo-ratio-denominator at changes[0].tempo.value.",
        req(None, TA, [{**E2, "tempo": {"value": "5/0", "note": "quarter"}}], **GRID))
    raw("changes-meter-denominator-3",
        "The entry's meter denominator is 3: allowed-value at changes[0].meter.denominator.",
        req(None, TA, [{**E2, "meter": {"numerator": 7, "denominator": 3}}], **GRID))
    raw("changes-grouping-sum-against-the-entrys-own-meter",
        "The entry's meter is 7/8 but its grouping 2+2 adds up to 4, the top-level numerator: grouping-sum at changes[0].beatGrouping is judged against the entry's own meter (7).",
        req(None, TA, [{**E2, "beatGrouping": [2, 2]}], **GRID))
    raw("changes-grouping-entry-zero",
        "A beat grouping entry of 0 in an entry: positive-whole-number at changes[0].beatGrouping[0].",
        req(None, TA, [{**E2, "beatGrouping": [0, 3, 2, 2]}], **GRID))


# ============================================================================= unavailableSpans scope (3.7)
MU0 = TL5("120", "quarter", 4, 4, [1, 1, 1, 1], 8)        # a beat is 4 frames: division 5 is 4/5 of a frame short
MU = [(3, TL5("120", "quarter", 2, 4, [1, 1], 8)),        # bars 3 to 5: two spans of 4 frames
      (6, TL5("60", "quarter", 1, 4, [1], 8)),            # bar 6: one span of 8 frames (division 5 available)
      (7, TL5("240", "quarter", 4, 4, [1, 1, 1, 1], 8))]  # from bar 7: four spans of 2 frames (2/5)
SCOPE = ("Eight Hz; bar 1 and 2 at 120 BPM 4/4 (spans of 4 frames), bars 3 to 5 in 2/4, bar 6 in 1/4 at 60 BPM "
         "(one span of 8 frames, so division 5 is available there), from bar 7 at 240 BPM 4/4 (spans of 2 frames). "
         "Division 5 is unavailable in a span shorter than 5 frames. ")


def build_scope():
    def scope(name, description, op, **fields):
        result("ops", "unavailable-scope-" + name, SCOPE + description, op, MU0, MU, **fields)

    result("grid", "unavailable-scope-grid-every-bar-of-the-range", SCOPE +
           "Grid of bars 4 to 8: every bar of the range is reported with every span, one run per equal stretch: spans 1 and 2 in bars 4 and 5 (4/5 of a frame a step), nothing in bar 6, all four spans in bars 7 and 8 (2/5).",
           None, MU0, MU, startBar=4, barCount=5, divisions=[5])
    scope("resolve-bars-2-and-3-merge-across-the-join",
          "Resolve at bars 2 and 3: spans 1 and 2 have the same step in both bars, so each is one run [2, 3] across the join; spans 3 and 4 exist only in bar 2.",
          "resolve", points=[coord(2, 1), coord(3, 1)], divisions=[5])
    scope("resolve-bars-2-and-100-two-runs",
          "Resolve at bars 2 and 100 reports bars 2 and 100 and nothing between them: runs [2, 2] (4/5 a step) and [100, 100] (2/5), although bars 3 to 99 are unavailable too.",
          "resolve", points=[coord(2, 1), coord(100, 1)], divisions=[5])
    scope("locate-bars-of-the-point-and-of-the-nearest-tick",
          "Locate frames 20 (bar 2, itself a tick) and 55 (bar 5, halfway between the ticks at 54 and 56, so the later tick, the first of bar 6, is chosen): the reported bars are 2, 5 and 6; bar 6 has no unavailable span, and the runs of bars 2 and 5 are apart.",
          "locate", times=[{"frame": "20"}, {"frame": "55"}], divisions=[2, 5])
    scope("offset-bars-of-the-targets-only",
          "Offset +1 bars from bar 2 (to bar 3) and +2 bars from bar 6 (to bar 8): only the bars of the answered targets, 3 and 8, are reported, not the bars the items start in.",
          "offset", items=[item((2, 1), 1, "bars"), item((6, 1), 2, "bars")], divisions=[5])
    scope("unphase-bars-of-the-answered-points",
          "Unphase in cycles of 1 bar from bar 1: cycles 1 and 2 are bars 2 and 3 (one run [2, 3] for spans 1 and 2), cycle 7 at phase 1/2 is bar 8.",
          "unphase", cycleLength=dur(1, "bars"), items=[{"cycle": "1", "phase": amount(0)}, {"cycle": "2", "phase": amount(0)},
                                                        {"cycle": "7", "phase": amount(1, 2)}], divisions=[5])
    scope("coincidence-bars-of-the-anchor-and-the-points",
          "Cycles of 2 and 3 bars meet every 6 bars: points at bars 1, 7 and 13 (periodBars 6) and the anchor's bar 1; the runs are [1, 1], [7, 7] and [13, 13] (the last two are 6 bars apart, so they never merge).",
          "coincidence", cycleLengths=[dur(2, "bars"), dur(3, "bars")], count=3, divisions=[5])
    scope("window-touches-part-of-a-run",
          "Window [41, 61) holds bars 4 and 5 (frames 40 to 56) and the first 5 frames of bar 6: the runs are cut to the bars it touches, [4, 5] for spans 1 and 2, although the first segments' run is [1, 5].",
          "window", **win(41, 61, [5]))
    check_window(FIXTURES[-1]["request"])
    scope("window-only-the-spans-it-touches",
          "Window [45, 50) touches span 2 of bar 4 (frames 44 to 48) and span 1 of bar 5 (frames 48 to 52): the entries are span 1 at bar [5, 5] and span 2 at [4, 4], and no other span or bar.",
          "window", **win(45, 50, [5]))
    scope("count-touches-part-of-a-run",
          "Count over [41, 61) with division 5: the same runs as the window (bar 6 has five ticks).",
          "count", **win(41, 61, [5]))


# ============================================================================= the cap and its precedence (3.7)
CAP0 = TL5("20", "quarter", 32, 32, [1] * 32, 1)
CAP = [(2, TL5("24", "quarter", 32, 32, [1] * 32, 1)), (3, TL5("30", "quarter", 32, 32, [1] * 32, 1)),
       (4, TL5("40", "quarter", 32, 32, [1] * 32, 1)), (5, TL5("48", "quarter", 32, 32, [1] * 32, 1)),
       (6, TL5("60", "quarter", 32, 32, [1] * 32, 1)), (7, TL5("15", "quarter", 8, 32, [1] * 8, 1)),
       (8, TL5("0.151", "quarter", 1, 32, [1], 1))]
FIFTY = list(range(1, 51))
CAP_TEXT = ("1 Hz, fifty divisions (1 to 50). Bar 1 and each change at bars 2 to 6 have 32 spans of well under one frame "
            "(every division unavailable in every span, and every segment's steps differ, so no run merges), bar 7 has 8 spans "
            "of half a frame, bar 8 on has one span of 49.67 frames in which only division 50 is unavailable. ")


def cap_entries(bars):
    r = req("grid", CAP0, CAP, startBar=1, barCount=bars, divisions=FIFTY)
    mp = mp_of(r)
    return len(M7.unavailable_runs(mp, FIFTY, [(1, bars, None)]))


def build_cap():
    assert cap_entries(7) == 10000 and cap_entries(8) == 10001
    r = req("grid", CAP0, CAP, startBar=1, barCount=8, divisions=FIFTY)
    raw("unavailable-entries-10001-grid-is-refused",
        CAP_TEXT + "Grid of bars 1 to 8 would list 10,001 unavailable spans (the 10,000 of bars 1 to 7 and one more in bar 8): limit-exceeded unavailable-entries, with no field. Exactly 10,000 (bars 1 to 7) is accepted; that large success is not stored.", r)
    # precedence: positions first
    r = req("grid", CAP0, CAP, startBar=1, barCount=300, divisions=FIFTY)
    mp = mp_of(r)
    lo, hi = mp.start(1), mp.start(301)
    assert M7.count_ticks_map(mp, FIFTY, lo, hi) > M7.POSITIONS
    assert len(M7.unavailable_runs(mp, FIFTY, [(1, 300, None)])) > M7.ENTRIES_LIMIT
    raw("unavailable-entries-precedence-grid-positions-win",
        CAP_TEXT + "A grid of 300 bars would break both limits (more than 200,000 positions, 10,001 entries): positions is judged first, so the refusal is limit-exceeded positions.", r)
    pts = [coord(b, 1) for b in range(1, 9)] + [coord(9, 2)]
    r = req("resolve", CAP0, CAP, points=pts, divisions=FIFTY)
    raw("unavailable-entries-precedence-resolve-item-failure-wins",
        CAP_TEXT + "Resolve at bars 1 to 8 (10,001 entries) and then span 2 of bar 9, which has one span: the item failure at points[8].span comes first, before the entries are counted.", r)
    mp = mp_of(req("count", CAP0, CAP, **win(0, 1, [1])))
    end = ce(mp.end())
    r = req("count", CAP0, CAP, **win(0, end + 1, FIFTY))
    assert len(M7.unavailable_runs(mp, FIFTY, M7.touched_blocks(mp, *M7.interval_map(mp, 0, end, "time")))) > M7.ENTRIES_LIMIT
    raw("unavailable-entries-precedence-count-endpoint-wins",
        CAP_TEXT + f"Count over frames [0, {end + 1}), one past the endpoint {end}: the endpoint refusal (bar-number at window.endFrameExclusive) comes before the entries.", r)


# ============================================================================= the terminal window
def pick_change_tempo():
    for tempo in range(121, 400):
        tl = TL5(str(tempo), "quarter", 4, 4, [1, 1, 1, 1], 48000)
        L = LA_TIMES(tl)
        if L - fl(L) > F(1, 2):
            return tempo
    raise AssertionError("no tempo")


def LA_TIMES(tl):
    """The end of a timeline whose last bar (bar 1,010,000) is a change to `tl`."""
    return (LAST - 1) * TA.B + tl.B


def build_terminal():
    tempo = pick_change_tempo()
    TX = TL5(str(tempo), "quarter", 4, 4, [1, 1, 1, 1], 48000)
    noop = [(2, TA), (5, TA)]
    LN = int(LAST * TA.B)
    for label, tl, changes, a_end, description in (
            ("no-op-map", TA, noop, LN, f"A no-op map (the top-level definition repeated at bars 2 and 5): L is 1,010,000 x 96,000 = {LN:,}, a whole number, exactly as without a map."),
            ("change-at-bar-1010000", TA, [(LAST, TX)], None,
             f"A change at bar 1,010,000 to {tempo} BPM (a last bar of {TX.B} frames) moves the end of the timeline to L = {LA_TIMES(TX)} (not a whole frame).")):
        mp = M7.Map(TA, [{"bar": b, "tl": t} for b, t in changes])
        L = mp.end()
        if label == "change-at-bar-1010000":
            assert L == LA_TIMES(TX)
        e_time, e_near = ce(L), ce(L + F(1, 2))
        assert e_near == e_time + 1
        d = [fl(mp.seg_of_bar(LAST).tl.L[0])]
        for assign, end, ok in (("time", e_time, True), ("time", e_time + 1, False),
                                ("nearest-frame", e_near, True), ("nearest-frame", e_near + 1, False)):
            op = "window" if ok else "count"
            name = f"terminal-{label}-{assign}-{'endpoint' if ok else 'one-past'}-{'accepted' if ok else 'refused'}"
            r = req(op, TA, changes, **win(e_time - 3, end, d, assign))
            text = (f"Assign {assign}, division {d[0]}, frames [{e_time - 3}, {end}): " +
                    (f"the endpoint ({'ceil(L)' if assign == 'time' else 'ceil(L + 1/2)'}) is accepted; the window holds the last ticks before L. " if ok else
                     f"one frame past the endpoint ({'ceil(L)' if assign == 'time' else 'ceil(L + 1/2)'}) is limit-exceeded bar-number at window.endFrameExclusive. "))
            if ok:
                add("ops", name, description + " " + text, r, derive(r))
                check_window(r)
            else:
                raw(name, description + " " + text, r)
    mp = M7.Map(TA, [{"bar": LAST, "tl": TX}])
    result("ops", "change-at-bar-1010000-is-accepted-and-defines-the-last-bar",
           f"A change at bar 1,010,000 (the largest at.bar) is accepted and defines the last bar: its start is {(LAST - 1) * 96000} and its fourth span starts a further {3 * TX.L[0]} frames on, at the new tempo.",
           "resolve", TA, [(LAST, TX)], points=[coord(LAST, 1), coord(LAST, 4)])
    raw("terminal-change-bar-1010001-is-refused",
        "With a change at bar 1,010,000, a coordinate in bar 1,010,001 is still above the last bar: limit-exceeded bar-number at points[0].bar.",
        req("resolve", TA, [(LAST, TX)], points=[coord(LAST + 1, 1)]))
    endt = fl(mp.end())
    result("ops", "terminal-change-locate-the-last-whole-frame",
           f"Frame {endt}, the last whole frame before L = {LA_TIMES(TX)}, is in bar 1,010,000 (the changed segment).",
           "locate", TA, [(LAST, TX)], times=[{"frame": str(endt)}])
    raw("terminal-change-locate-the-frame-at-the-end-is-refused",
        f"Frame {endt + 1} is at or after L: limit-exceeded bar-number at times[0].",
        req("locate", TA, [(LAST, TX)], times=[{"frame": str(endt + 1)}]))
    result("ops", "terminal-no-op-map-bar-1010000-span-4",
           "In a no-op map the last span of the last bar starts at 1,010,000 x 96,000 - 24,000 frames, as without a map.",
           "resolve", TA, noop, points=[coord(LAST, 4)])
    raw("terminal-no-op-map-bar-1010001-is-refused",
        "In a no-op map a coordinate in bar 1,010,001 is limit-exceeded bar-number at points[0].bar, as at 0.6.",
        req("resolve", TA, noop, points=[coord(LAST + 1, 1)]))


# ============================================================================= the accumulated remainder
def build_remainder():
    primes = [7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67]
    tls = [TL5(str(p), "quarter", 4, 4, [1, 1, 1, 1], 48000) for p in primes]
    result("ops", "remainder-a-16-segment-map-of-small-tempos-stays-representable",
           "Bars 1 to 16 each at a different tempo (7, 11, 13, ... 67 BPM): bar 17 starts at the exact sum of sixteen bar lengths, a remainder whose denominator is the product of the sixteen primes (about 2.6e23, far below 2^127 - 1), so it is answered.",
           "resolve", tls[0], [(i + 1, t) for i, t in enumerate(tls) if i], points=[coord(17, 1)])
    big = [999999999989, 999999999961, 999999999959, 999999999937]
    tls = [TL5(f"{p}/1", "quarter", 4, 4, [1, 1, 1, 1], 48000) for p in big]
    ch = [(i + 1, t) for i, t in enumerate(tls) if i]
    result("ops", "remainder-four-coprime-12-digit-tempos-answer-bar-4",
           "Four ratio tempos of 12 digits (primes just below 10^12), one a bar for bars 1 to 4: bar 4 starts after three bars, a denominator of about 10^36, below 2^127 - 1 (about 1.7 x 10^38), so it is answered.",
           "resolve", tls[0], ch, points=[coord(4, 1)])
    raw("remainder-four-coprime-12-digit-tempos-refuse-bar-5",
        "The same map: bar 5 starts after four bars, a denominator of about 10^48, above 2^127 - 1: unrepresentable-value at points[0] (exact-value-bound; never an approximation).",
        req("resolve", tls[0], ch, points=[coord(5, 1)]))


# ============================================================================= no-op, empty, ratio
def build_equalities():
    noop = [(2, TA), (5, TA)]
    window_fields = win(90000, 190000, [30000])
    for suffix, changes in (("no-map-twin", None), ("no-op-map", noop)):
        text = ("The request without changes: the 0.6 answer with the version 0.7." if changes is None else
                "The same request with a no-op map (the top-level definition repeated at bars 2 and 5): every position, count and time is the same, and the three documented metadata families differ.")
        result("ops", f"no-op-window-division-30000-{suffix}",
               "Division 30,000 (a step of 4/5 frame) over frames [90,000, 190,000): bar 1 span 4 and the four spans of bar 2. " + text +
               ("" if changes is None else " unavailableSpans carries firstBar and lastBar: span 4 is one run [1, 2], spans 1 to 3 are runs [2, 2]."),
               "window", TA, changes, **window_fields)
        result("ops", f"no-op-coincidence-2-and-3-bars-{suffix}",
               "Cycles of 2 and 3 bars, count 2. " + text +
               ("" if changes is None else " The period is reported in the class's own member, periodBars 6, not periodFrames and periodSeconds."),
               "coincidence", TA, changes, cycleLengths=[dur(2, "bars"), dur(3, "bars")], count=2)
        result("ops", f"no-op-phase-2-bars-{suffix}",
               "Phase in 2-bar cycles of three points. " + text +
               ("" if changes is None else " A cycle in bars has no constant length in frames, so cycleFrames, loopCycles and loopFrames are absent."),
               "phase", TA, changes, cycleLength=dur(2, "bars"),
               points=[{"coordinate": coord(1, 1)}, {"coordinate": coord(4, 3, F(1, 2))}, {"frame": "400000"}])
    for op, fields in (("grid", dict(GRID)), ("resolve", {"points": [coord(2, 3, F(1, 2))]}),
                       ("count", win(0, 200000, [3]))):
        for suffix, changes in (("changes-omitted", None), ("changes-empty-list", [])):
            folder = "grid" if op == "grid" else "ops"
            result(folder, f"{op}-{suffix}",
                   f"{op} at 120 BPM 4/4 and 48 kHz with {'no changes member' if changes is None else 'changes: []'}: an empty list behaves exactly as an omitted one, byte for byte (the 0.6 answer with the version 0.7).",
                   None if op == "grid" else op, TA, changes, **fields)
    result("ops", "ratio-tempo-in-a-map-resolve",
           "400/3 quarter notes a minute from bar 2 (a bar of 43,200 frames; the first segment is 120 BPM): bar 2 starts at 96,000 and bar 3 at 139,200; bar 3 span 2 at 1/3 is reached by division 3.",
           "resolve", TA, [(2, TR)], points=[coord(2, 1), coord(3, 2, F(1, 3))], divisions=[3])
    result("ops", "ratio-tempo-in-a-map-offset-whole-note",
           "A ratio tempo at the top and a decimal tempo from bar 2: +1 whole-notes from bar 1 span 3 and +1 bars from bar 1 span 3 at 1/2 cross the join with the measure of their unit.",
           "offset", TR, [(2, T1)], items=[item((1, 3), 1, "whole-notes"), item((1, 3, F(1, 2)), 1, "bars")])


# ============================================================================= the 30 class C probes
def build_probes():
    requests = [json.loads(line) for line in
                (ROOT / "fixtures/compat/generated-0-6.jsonl").read_text(encoding="utf-8").splitlines()][200:230]
    labels = [line.split("\t")[0] for line in
              (ROOT / "fixtures/compat/outcomes-0-6.tsv").read_text(encoding="utf-8").splitlines()
              if line.startswith("c06/changes/")]
    assert len(requests) == len(labels) == 30
    out = ["# The expected 0.7 answer of each of the 30 `c06/changes/<operation>-<empty|valid|malformed>` probes of the frozen",
           "# 0.6 baseline (class C of the compatibility inventory), derived by model_0_7.py: the recorded request with",
           '# "version":"0.6" replaced by "version":"0.7". The empty list equals the answer to the same request without',
           "# changes; the valid entry gives its map result; the malformed entry its refusal (code, rule and field path).",
           "# Columns: label, kind, byte length of the response text, SHA-256 of it, and for an error the full text."]
    for label, r in zip(labels, requests):
        assert r["version"] == "0.6" and G.compact(r).count('"version":"0.6"') == 1
        r = dict(r, version="0.7")
        doc = derive(r)
        if label.endswith("-empty"):
            twin = {k: v for k, v in r.items() if k != "changes"}
            assert doc == derive(twin), label
        elif label.endswith("-malformed"):
            assert doc["kind"] == "error" and doc["field"] == "changes[0].at.bar", label
        else:
            assert doc["kind"] != "error", label
        text = G.compact(doc)
        data = text.encode("utf-8")
        cols = [label, doc["kind"], str(len(data)), hashlib.sha256(data).hexdigest()]
        if doc["kind"] == "error":
            cols.append(text)
        out.append("\t".join(cols))
    return "\n".join(out) + "\n"


# ============================================================================= assembly
def build_all():
    if not FIXTURES:
        build_worked()
        build_joins()
        build_preroll()
        build_refusals()
        build_scope()
        build_cap()
        build_terminal()
        build_remainder()
        build_equalities()
    return FIXTURES


def render(f):
    if f["folder"] != "raw":
        return G.result_text(f)
    if isinstance(f["request"], str):
        shown = dict(f, request={})
        text = G.raw_text(shown)
        return text.replace('{ "text": "{}" }', "{ \"text\": " + G.js(f["request"]) + " }", 1)
    return G.raw_text(f)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


SCRIPTS = ("model.py", "model_0_5.py", "model_0_6.py", "model_0_7.py", "generate_fixtures.py",
           "generate_fixtures_0_5.py", "generate_fixtures_0_7.py", "probe_results_0_7.py")
PROBE_FILES = ("grid/tempo-ratio-original-probe-at-0-7.json", "grid/version-0-7-original-probe-at-0-7.json")


def main():
    checked, diffs = M7.gate(ROOT)
    assert not diffs, diffs
    print(f"gate 1: {checked} recorded 0.6 results reproduced byte for byte (answer and one-segment map)")
    print("gate 2: section 2 of the proposal re-derived,", M7.gate_section_2(), "checks")
    build_all()
    written, sizes = {}, {}
    for f in FIXTURES:
        path = f"{OUT}/{f['folder']}/{f['name']}.json"
        data = render(f).encode("utf-8")
        assert path.rsplit("/", 1)[1] not in PROBE_FILES
        (ROOT / path).parent.mkdir(parents=True, exist_ok=True)
        (ROOT / path).write_bytes(data)
        written[path] = sha256(data)
        sizes[path] = len(data)
    tsv = build_probes().encode("utf-8")
    (ROOT / OUT / "changes-probes-expected.tsv").write_bytes(tsv)
    written[f"{OUT}/changes-probes-expected.tsv"] = sha256(tsv)
    sizes[f"{OUT}/changes-probes-expected.tsv"] = len(tsv)
    for name in PROBE_FILES:
        path = f"{OUT}/{name}"
        written[path] = sha256((ROOT / path).read_bytes())
        sizes[path] = len((ROOT / path).read_bytes())
    lines = {f"fixtures/derivation/{s}": sha256((HERE / s).read_bytes()) for s in SCRIPTS}
    lines.update(written)
    (HERE / "MANIFEST-0.7.sha256").write_text("".join(f"{h}  {p}\n" for p, h in sorted(lines.items())),
                                              encoding="utf-8")
    counts = {}
    for f in FIXTURES:
        counts[f["folder"]] = counts.get(f["folder"], 0) + 1
    new_bytes = sum(len(render(f).encode()) for f in FIXTURES) + len(tsv)
    print("fixtures:", dict(sorted(counts.items())), "total", len(FIXTURES), "+ tsv + 2 probe files")
    print("new bytes (without the two probe files):", new_bytes)
    for path, size in sorted(sizes.items(), key=lambda kv: -kv[1])[:8]:
        print("  largest", size, path)


if __name__ == "__main__":
    main()
