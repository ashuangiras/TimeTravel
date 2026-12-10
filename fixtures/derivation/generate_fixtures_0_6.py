"""Derive the TimeTravel 0.6 fixtures (pre-roll and signed positions) from the independent exact model.

    python3 fixtures/derivation/generate_fixtures_0_6.py

Writes (relative to the repository root, and nowhere else) the files of `fixtures/contract-0.6/`
(`grid/`, `ops/` and `raw/`, the file `e3-expected.tsv`) and `fixtures/derivation/MANIFEST-0.6.sha256`
(SHA-256 of the scripts and of every file written). It reads, and never writes, the frozen records under
`fixtures/compat/` and the raw fixtures of earlier contracts, and it never touches `MANIFEST.sha256`,
`MANIFEST-0.5.sha256` or any fixture of an earlier contract.

Every request value and every expected document is computed by `model.py`, `model_0_5.py` and
`model_0_6.py` (exact `Fraction` arithmetic), never typed by hand and never taken from the engine. The only
literals are the prose of the descriptions and the error messages of the contract. Standard library only;
not run by scripts/check.sh.
"""
import hashlib
import json
import re
import sys
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import generate_fixtures as G  # noqa: E402  (request, error, raw_text, result_text, compact)
import generate_fixtures_0_5 as G5  # noqa: E402  (the request of the 0.5 probe that named 0.6)
from model import C, FR, SEC, D127, ce, fl, fr, coord_doc, dur  # noqa: E402
from model_0_5 import TL5, resolve_doc  # noqa: E402
import model_0_6 as M6  # noqa: E402

ROOT = HERE.parents[1]
OUT = "fixtures/contract-0.6"
VERSION = "0.6"
SUPPORTED = ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]

# ----------------------------------------------------------------------------- timelines
TA = TL5("120", "quarter", 4, 4, [1, 1, 1, 1], 48000)       # a beat is 24,000 frames, a bar 96,000
TT = TL5("40", "quarter", 4, 4, [1, 1, 1, 1], 1)            # a beat is 1.5 frames, a bar 6
TU = TL5("128", "quarter", 7, 8, [2, 2, 3], 44100)          # uneven 7/8: a bar is 72,351.5625 frames
TR = TL5("400/3", "quarter", 4, 4, [1, 1, 1, 1], 48000)     # a ratio tempo
TF = TL5("11", "quarter", 4, 4, [1, 1, 1, 1], 1)            # a bar is 21.81... frames: 1000 bars = 21,818.18...
TBIG = TL5("120", "quarter", 4, 4, [1, 1, 1, 1], 1_000_000)  # a bar is 2,000,000 frames

FIXTURES = []
_names = set()


def add(folder, name, description, request, expected):
    assert (folder, name) not in _names, name
    _names.add((folder, name))
    assert description.isascii() and name.isascii(), name
    FIXTURES.append({"folder": folder, "name": name, "description": description,
                     "request": request, "expected": expected})


def request(op, tl, **fields):
    return G.request(op, tl, VERSION, **fields)


def answered(req):
    """The model's answer to a request document."""
    return M6.answer(req)


def coord(b, s, f=0):
    return {"bar": b, "span": s, "fraction": fr(F(f))}


def win(a, b, divs, assign=None, rounding=False):
    fields = {"window": {"firstFrame": str(a), "endFrameExclusive": str(b)}, "divisions": list(divs)}
    if assign:
        fields["assign"] = assign
    if rounding:
        fields["frameRounding"] = "nearest"
    return fields


def result(folder, name, description, op, tl, **fields):
    req = request(op, tl, **fields)
    add(folder, name, description, req, answered(req))


# ============================================================================= grid
def build_grid():
    result("grid", "grid-start-bar-0-two-bars-division-2",
           "120 BPM, 4/4, 48 kHz, bars 0 and 1 with division 2: bar 0 starts at frame -96,000, bar 1 at frame 0, and the half-beat ticks of bar 0 are at negative frames.",
           None, TA, startBar=0, barCount=2, divisions=[2])
    result("grid", "grid-start-bar-minus-1-one-bar",
           "Bar -1 alone, no divisions: the bar starts at frame -192,000 and ends at -96,000, the start of bar 0.",
           None, TA, startBar=-1, barCount=1, divisions=[])
    result("grid", "grid-start-bar-floor-minus-999",
           "40 BPM at 1 Hz (a bar is 6 frames): bar -999 is the lowest bar, starting at frame -6,000; division 1 shows each beat start.",
           None, TT, startBar=-999, barCount=1, divisions=[1])
    result("grid", "grid-start-bar-0-uneven-7-8",
           "128 BPM, 7/8 grouped 2+2+3, 44.1 kHz: a bar is 72,351.5625 frames, so bar 0 starts at frame -72,352 with remainder 7/16 (a fractional-frame bar boundary before the origin); division 3.",
           None, TU, startBar=0, barCount=2, divisions=[3])
    result("grid", "grid-start-bar-0-nearest-frames",
           "40 BPM at 1 Hz, bar 0, division 1 with frameRounding nearest: the ticks at -6, -4.5, -3 and -1.5 have nearest frames -6, -4, -3 and -1 (an exact half goes to the later frame).",
           None, TT, startBar=0, barCount=1, divisions=[1], frameRounding="nearest")
    result("grid", "grid-ratio-tempo-start-bar-0",
           "The ratio tempo 400/3 is still read at 0.6: bar 0 of 400/3 quarter notes a minute, division 3.",
           None, TR, startBar=0, barCount=1, divisions=[3])
    # E2: the 0.5 probe that named 0.6 (an unsupported version then) is a valid request now.
    original = G5.grid_text("0.6", "400/3")
    add("grid", "tempo-ratio-original-probe-at-0-6",
        "The exact request of contract-0.5/raw/tempo-ratio-at-0-6 (before it was retargeted to 0.7): a grid at the ratio tempo 400/3 that names 0.6. The 0.5 build refused it as an unsupported version; the 0.6 build answers it.",
        original, answered(original))


# ============================================================================= resolve
def build_resolve():
    result("ops", "resolve-bar-0-span-4-worked-example",
           "120 BPM, 4/4, 48 kHz: bar 0, span 4, fraction 0 is one beat before bar 1: frame -24,000, -1/2 s.",
           "resolve", TA, points=[coord(0, 4)], frameRounding="nearest")
    result("ops", "resolve-bars-minus-1-0-1-layout",
           "The start of bars -1, 0 and 1: frames -192,000, -96,000 and 0.",
           "resolve", TA, points=[coord(-1, 1), coord(0, 1), coord(1, 1)])
    result("ops", "resolve-one-seventh-of-a-beat-before-bar-1",
           "Bar 0 span 4 at 6/7 of the span: -24000/7 = -3,428 4/7 frames, written frame -3,429 with remainder 3/7; the two frames are -3,429 and -3,428 and the nearest is -3,429.",
           "resolve", TA, points=[coord(0, 4, F(6, 7))], frameRounding="nearest")
    result("ops", "resolve-floor-bar-minus-999",
           "Bar -999 is the lowest bar: its start is -1,000 bars, frame -96,000,000.",
           "resolve", TA, points=[coord(-999, 1)])
    result("ops", "resolve-uneven-7-8-before-origin",
           "128 BPM, 7/8 grouped 2+2+3, 44.1 kHz: coordinates in bar 0 and bar -1 land on fractional frames below zero.",
           "resolve", TU, points=[coord(0, 3, F(1, 2)), coord(-1, 1, F(1, 3))], frameRounding="nearest")
    result("ops", "resolve-ratio-tempo-bar-0",
           "400/3 quarter notes a minute: bar 0, span 2 at 1/7, with division 7 reaching it.",
           "resolve", TR, points=[coord(0, 2, F(1, 7))], divisions=[7])
    result("ops", "resolve-ticks-at-1-5-frame-steps-nearest-frame",
           "40 BPM at 1 Hz: the ticks at -1.5 and 1.5 frames have nearest frames -1 and 2 (an exact half goes to the later frame).",
           "resolve", TT, points=[coord(0, 4), coord(1, 2), coord(0, 3), coord(1, 1)], frameRounding="nearest")
    result("ops", "resolve-division-reach-in-bar-0",
           "Bar 0, span 4, one half: the divisions 2 and 4 reach it, 5 does not.",
           "resolve", TA, points=[coord(0, 4, F(1, 2))], divisions=[2, 4, 5])


# ============================================================================= reexpress
def build_reexpress():
    def frame_point(frame, remainder=None):
        p = {"frame": str(frame)}
        if remainder is not None:
            p["remainder"] = fr(F(remainder))
        return p

    def coordinate_point(b, s, f=0):
        return {"coordinate": coord(b, s, f)}

    def one(name, description, points, instants, rates, nearest=False, tl=TA):
        fields = {"points": points, "sampleRates": rates}
        if nearest:
            fields["frameRounding"] = "nearest"
        req = request("reexpress", tl, **fields)
        add("ops", name, description, req, M6.reexpress_doc6(tl, instants, rates, nearest, VERSION))

    one("reexpress-negative-frame-to-other-rates",
        "-24,000 frames at 48 kHz is -0.5 s: -22,050 frames at 44.1 kHz and -48,000 at 96 kHz.",
        [frame_point(-24000)], [FR(-24000)], [44100, 96000])
    one("reexpress-coordinate-bar-0",
        "Bar 0, span 4 resolved and re-expressed at 44.1 kHz: -22,050 frames.",
        [coordinate_point(0, 4)], [C(0, 4)], [44100])
    ties = [(-1, F(1, 2)), (-2, F(1, 2)), (0, F(1, 2)), (-6, F(1, 2)), (5, F(1, 2)), (-1000, F(1, 2))]
    one("reexpress-half-frame-ties-nearest",
        "A frame with remainder 1/2 goes to the later frame: -1 1/2 -> 0, -2 1/2 -> -1, 0 1/2 -> 1, -6 1/2 -> -5, 5 1/2 -> 6, -1000 1/2 -> -999.",
        [frame_point(f, r) for f, r in ties], [FR(f, r) for f, r in ties], [48000], nearest=True)
    translated = [(-4, F(1, 3)), (-4 + 7, F(1, 3)), (-4, F(2, 3)), (3, F(2, 3))]
    one("reexpress-nearest-translates-by-whole-frames",
        "nearest(t + k) = nearest(t) + k: -4 1/3 and 3 1/3 differ by 7 and so do their nearest frames; so do -4 2/3 and 3 2/3.",
        [frame_point(f, r) for f, r in translated], [FR(f, r) for f, r in translated], [48000], nearest=True)


# ============================================================================= locate
def build_locate():
    def frames(*values):
        return [{"frame": str(v)} for v in values], [FR(v) for v in values]

    times, insts = frames(-24000, -1, -96000, -96001, -96000000)
    req = request("locate", TA, times=times)
    add("ops", "locate-negative-frames",
        "A frame before the origin is located in bar 0 or below: -24,000 is bar 0 span 4; -96,000 is the start of bar 0 (the later bar); -96,001 is the last frame fraction of bar -1; -96,000,000 is the start of bar -999.",
        req, answered(req))
    req = request("locate", TA, times=[{"seconds": fr(F(-1, 2))}, {"seconds": fr(F(-1, 3))},
                                      {"seconds": fr(F(-2))}, {"seconds": fr(F(-2000))}])
    add("ops", "locate-negative-seconds",
        "Negative seconds are exact: -1/2 s is bar 0 span 4; -1/3 s is -16,000 frames; -2 s is the start of bar 0; -2,000 s is the start of bar -999.",
        req, answered(req))
    req = request("locate", TA, times=[{"frame": "-3429", "remainder": fr(F(3, 7))}])
    add("ops", "locate-fractional-negative-frame",
        "Frame -3,429 with remainder 3/7 is -3,428 4/7: bar 0, span 4, fraction 6/7.",
        req, answered(req))
    req = request("locate", TA, times=[{"frame": "-1"}, {"frame": "-6000"}, {"frame": "-6001"}, {"frame": "1"}],
                  divisions=[2, 3])
    add("ops", "locate-quantized-across-zero",
        "With divisions 2 and 3: -1 is 1 frame before the tick at 0; -6,000 is exactly between the ticks -12,000 and 0 so the later one is chosen; -6,001 is nearer -12,000; 1 is after the tick at 0.",
        req, answered(req))
    req = request("locate", TU, times=[{"frame": "-1"}, {"frame": "-36000"}, {"frame": "-72351"},
                                       {"frame": "-72352"}, {"frame": "-72352", "remainder": fr(F(7, 16))}])
    add("ops", "locate-uneven-7-8-fractional-bar-boundary",
        "7/8 grouped 2+2+3 at 128 BPM and 44.1 kHz: the bar line before the origin is at frame -72,352 and 7/16, so -72,352 is in bar -1, -72,351 is in bar 0, and the exact bar line is the start of bar 0.",
        req, answered(req))


# ============================================================================= offset
def build_offset():
    def item(origin, amount, unit):
        return {"from": coord(*origin), "by": {"amount": fr(F(amount)), "unit": unit}}

    req = request("offset", TA, items=[item((1, 1), -1, "spans"), item((1, 1), -24000, "frames"),
                                       item((1, 1), F(-1, 2), "seconds"), item((1, 1), F(-1, 4), "bars"),
                                       item((1, 1), F(-1, 4), "whole-notes")])
    add("ops", "offset-one-beat-before-bar-1",
        "From bar 1 span 1 back by one span, 24,000 frames, half a second, a quarter of a bar or a quarter of a whole note: each is bar 0, span 4.",
        req, answered(req))
    req = request("offset", TA, items=[item((0, 4, F(1, 2)), 1, "bars"), item((0, 4, F(1, 2)), 3, "spans"),
                                       item((-1, 2), 96000, "frames")])
    add("ops", "offset-forward-across-zero",
        "From before the origin forward past it: bar 0 span 4 half way plus a bar is bar 1 span 4 half way; plus three spans is bar 1 span 3 half way; bar -1 span 2 plus 96,000 frames is bar 0 span 2.",
        req, answered(req))
    req = request("offset", TA, items=[item((-5, 2, F(1, 3)), -2, "bars"), item((-5, 2, F(1, 3)), 7, "spans"),
                                       item((-5, 2, F(1, 3)), 1, "whole-notes")])
    add("ops", "offset-from-a-negative-bar",
        "The source may itself be before the origin: bar -5 span 2 at 1/3, back two bars, forward seven spans or a whole note.",
        req, answered(req))
    req = request("offset", TU, items=[item((1, 1), -1, "spans"), item((1, 1), -3, "spans"),
                                       item((1, 1), -1, "frames"), item((1, 1), F(-1, 3), "bars")])
    add("ops", "offset-uneven-7-8-before-origin",
        "7/8 grouped 2+2+3: back from bar 1 by one span (the 3-beat span of bar 0), three spans, one frame, or a third of a bar.",
        req, answered(req))
    req = request("offset", TA, items=[item((1, 1), -1000, "bars"), item((1, 1), -999, "bars"),
                                       item((1, 1), -96_000_000, "frames")])
    add("ops", "offset-reaches-the-floor",
        "From bar 1 back 1,000 bars (or 96,000,000 frames) is exactly the start of bar -999, the lowest time; 999 bars is the start of bar -998.",
        req, answered(req))
    req = request("offset", TR, items=[item((1, 1), -1, "spans"), item((1, 1), F(-1, 3), "bars")])
    add("ops", "offset-ratio-tempo-before-origin",
        "At the ratio tempo 400/3 an offset before bar 1 is answered too.",
        req, answered(req))


# ============================================================================= window and count
def build_window_and_count():
    def pair(base, description, tl, a, b, divs, assign=None, rounding=False, ops=("window", "count")):
        for op in ops:
            fields = win(a, b, divs, assign, rounding if op == "window" else False)
            req = request(op, tl, **fields)
            add("ops", f"{op}-{base}", description.replace("{op}", op), req,
                answered(req))

    pair("across-zero-division-2", "A {op} of [-48,000, 48,000) with division 2: eight ticks, four before the origin and four after, in musical order.",
         TA, -48000, 48000, [2])
    pair("tiling-left-block", "The window [-96,000, 0) (bar 0) with divisions 5 and 6: with the next block it tiles the two bars.",
         TA, -96000, 0, [5, 6])
    pair("tiling-right-block", "The window [0, 96,000) (bar 1) with divisions 5 and 6: the tick at time 0 is here, not in [-96,000, 0).",
         TA, 0, 96000, [5, 6])
    pair("tiling-two-bars", "The count of the window [-96,000, 96,000) with divisions 5 and 6 is the sum of the counts of the two blocks (the listing of the union is the two listings, so it is not stored).",
         TA, -96000, 96000, [5, 6], ops=("count",))
    pair("tie-time-minus-2-minus-1", "40 BPM, 1 Hz, division 1, by exact time: the tick at -1.5 frames (frame -2, remainder 1/2) is in [-2, -1).",
         TT, -2, -1, [1], "time")
    pair("tie-time-minus-1-0", "40 BPM, 1 Hz, division 1, by exact time: the window [-1, 0) holds no tick (the tick at -1.5 is in [-2, -1)).",
         TT, -1, 0, [1], "time")
    pair("tie-nearest-minus-1-0", "40 BPM, 1 Hz, division 1, by nearest frame: the tick at -1.5 has nearest frame -1, so it is in [-1, 0).",
         TT, -1, 0, [1], "nearest-frame")
    pair("tie-nearest-minus-2-minus-1", "40 BPM, 1 Hz, division 1, by nearest frame: [-2, -1) holds no tick.",
         TT, -2, -1, [1], "nearest-frame")
    pair("uneven-7-8-fractional-bar-line", "7/8 grouped 2+2+3 at 128 BPM and 44.1 kHz, division 3, the window [-72,360, -72,340): the bar line at frame -72,351.5625 is inside, and its tick belongs to the later bar.",
         TU, -72360, -72340, [3])
    pair("small-window-in-bar-0-of-a-huge-grid", "120 BPM at 1 MHz with division 300,000: a whole bar would hold 1,200,000 ticks, but this 20-frame window before the origin holds a dozen and is answered.",
         TBIG, -1000020, -1000000, [300000])
    pair("at-the-lowest-start-by-time", "11 BPM at 1 Hz: the lowest time is -21,818.18 frames, so -21,819 is the lowest first frame by exact time.",
         TF, -21819, -21814, [1], "time")
    pair("at-the-lowest-start-by-nearest-frame", "11 BPM at 1 Hz: by nearest frame the lowest first frame is -21,818 (the lowest time plus one half, floored).",
         TF, -21818, -21813, [1], "nearest-frame")
    req = request("window", TBIG, **win(-2000000, 0, [300000]))
    add("raw", "window-full-bar-over-the-position-cap",
        "The same timeline and division with the window of the whole of bar 0 ([-2,000,000, 0)): 1,200,000 ticks, more than the 200,000 a window may hold, so it is refused.",
        req, G.error(VERSION, "limit-exceeded", limit=("positions", str(G.CAP)), message=G.M_POSITIONS_WINDOW,
                     suggestion=G.S_POSITIONS_WINDOW))
    req = request("count", TBIG, **win(-2000000, 0, [300000]))
    add("ops", "count-full-bar-0-of-the-huge-grid",
        "The count of the whole of bar 0 for the same division: 1,200,000, answered although a window of it would be refused.",
        req, answered(req))


# ============================================================================= phase, unphase, coincidence
def build_cycles():
    def phase(name, description, tl, amount, unit, anchor, points):
        fields = {"cycleLength": dur(amount, unit), "points": [M6.M.inst_json(p) for p in points]}
        if anchor is not None:
            fields["anchor"] = M6.M.inst_json(anchor)
        req = request("phase", tl, **fields)
        add("ops", name, description, req, answered(req))

    def unphase(name, description, tl, amount, unit, anchor, items, divs=(), nearest=False):
        fields = {"cycleLength": dur(amount, unit),
                  "items": [{"cycle": str(c), "phase": fr(F(p))} for c, p in items]}
        if anchor is not None:
            fields["anchor"] = M6.M.inst_json(anchor)
        if divs:
            fields["divisions"] = list(divs)
        if nearest:
            fields["frameRounding"] = "nearest"
        req = request("unphase", tl, **fields)
        add("ops", name, description, req, answered(req))

    phase("phase-anchor-before-origin",
          "A cycle of one bar anchored at bar -2: the instants of bar -2, bar -1 (half way through span 3), bar 1 and bar 2 are cycles 0, 1, 3 and 4.",
          TA, 1, "bars", C(-2, 1), [C(-2, 1), C(-1, 3, F(1, 2)), C(1, 1), C(2, 2)])
    phase("phase-negative-frame-and-seconds-instants",
          "Instants given as a negative frame and negative seconds, with a negative frame as the anchor.",
          TA, 1, "bars", FR(-96000), [FR(-48000), SEC(F(-3, 2)), FR(-96001), SEC(F(1, 2))])
    phase("phase-cycle-in-spans-uneven-before-origin",
          "7/8 grouped 2+2+3, a cycle of three spans counted from bar -1 span 1: instants before and after the origin.",
          TU, 3, "spans", C(-1, 1), [C(-1, 3, F(1, 2)), C(0, 1), C(1, 1)])
    unphase("unphase-before-origin-is-answered",
            "A cycle of one bar from the origin: cycle -1 phase 1/2 is bar 0 span 3, cycle -3 phase 0 is the start of bar -2, cycle 0 phase 0 is the origin, cycle 1 phase 1/2 is bar 2 span 3.",
            TA, 1, "bars", None, [(-1, F(1, 2)), (-3, 0), (0, 0), (1, F(1, 2))], divs=[2], nearest=True)
    unphase("unphase-cycle-in-spans-uneven",
            "7/8 grouped 2+2+3, a cycle of three spans from the origin: negative cycles reach bars 0 and -1.",
            TU, 3, "spans", None, [(-1, 0), (-1, F(1, 2)), (-3, F(1, 3))])
    unphase("unphase-anchor-before-origin",
            "A cycle of 24,000 frames anchored at frame -48,000: cycles 0 to 3 reach the origin and cycle -1 is before the anchor.",
            TA, 24000, "frames", FR(-48000), [(0, 0), (2, 0), (3, F(1, 2)), (-1, 0)])
    unphase("unphase-reaches-the-floor",
            "A cycle of one bar from the origin: cycle -1,000 phase 0 is the start of bar -999, the lowest time, and cycle -999 is the start of bar -998.",
            TA, 1, "bars", None, [(-1000, 0), (-999, 0)])

    def coincidence(name, description, tl, cycles, anchor, count):
        fields = {"cycleLengths": [dur(a, u) for a, u in cycles], "count": count}
        if anchor is not None:
            fields["anchor"] = M6.M.inst_json(anchor)
        req = request("coincidence", tl, **fields)
        add("ops", name, description, req, answered(req))

    coincidence("coincidence-anchor-before-origin",
                "Cycles of a third and a quarter of a bar from an anchor at bar -1: the common period is one bar, so the points are at bar -1, bar 0 and bar 1.",
                TA, [(F(1, 3), "bars"), (F(1, 4), "bars")], C(-1, 1), 3)
    coincidence("coincidence-anchor-negative-seconds",
                "A cycle of 1/2 s and one of 3/4 s from an anchor at -1 s: a period of 1.5 s, so the second point is at 0.5 s.",
                TA, [(F(1, 2), "seconds"), (F(3, 4), "seconds")], SEC(-1), 2)


# ============================================================================= raw cases
def error(code, field, **kw):
    if "limit" in kw:
        kw["limit"] = (kw["limit"][0], str(kw["limit"][1]))
    return G.error(VERSION, code, field=field, **kw)


def pre_roll(path):
    return M6.pre_roll(VERSION, path).doc


def decimal_text(path):
    return M6.decimal_text(VERSION, path).doc


def raw(name, description, req, expected):
    add("raw", name, description, req, expected)


def build_raw():
    one_point = lambda b: {"points": [coord(b, 1)]}  # noqa: E731
    raw("grid-start-bar-minus-1000", "startBar -1000 is more than 1,000 bars before bar 1 (the lowest start bar is -999).",
        request(None, TA, startBar=-1000, barCount=1, divisions=[]), pre_roll("startBar"))
    raw("grid-start-bar-far-below-the-floor", "A start bar far below the floor, written as a JSON number of any size, is the same refusal.",
        request(None, TA, startBar=-99999999999999999999, barCount=1, divisions=[]), pre_roll("startBar"))
    raw("grid-start-bar-above-the-limit-is-unchanged", "startBar 1,000,001 is above the start bar limit of 1,000,000, as before.",
        request(None, TA, startBar=1000001, barCount=1, divisions=[]),
        error("limit-exceeded", "startBar", limit=("start-bar", 1000000), message="Start bar is above the limit of 1000000."))
    raw("resolve-bar-minus-1000", "A coordinate in bar -1000 is refused at its bar.",
        request("resolve", TA, **one_point(-1000)), pre_roll("points[0].bar"))
    raw("resolve-bar-above-the-limit-is-unchanged", "A coordinate in bar 1,010,001 is above the bar number limit, as before.",
        request("resolve", TA, **one_point(1010001)),
        error("limit-exceeded", "points[0].bar", limit=("bar-number", 1010000),
              message="Points[0] bar is above the limit of 1010000."))
    raw("reexpress-coordinate-bar-minus-1000", "A reexpress coordinate in bar -1000.",
        request("reexpress", TA, points=[{"coordinate": coord(-1000, 1)}], sampleRates=[44100]),
        pre_roll("points[0].coordinate.bar"))
    raw("offset-from-bar-minus-1000", "An offset source in bar -1000 is refused at the source's bar.",
        request("offset", TA, items=[{"from": coord(-1000, 1), "by": {"amount": fr(F(1)), "unit": "bars"}}]),
        pre_roll("items[0].from.bar"))
    raw("phase-anchor-bar-minus-1000", "A phase anchor in bar -1000.",
        request("phase", TA, cycleLength=dur(1, "bars"), anchor={"coordinate": coord(-1000, 1)},
                points=[{"coordinate": coord(1, 1)}]), pre_roll("anchor.coordinate.bar"))
    raw("phase-point-bar-minus-1000-after-a-valid-point", "The second point is in bar -1000: the first is fine, the second is named.",
        request("phase", TA, cycleLength=dur(1, "bars"),
                points=[{"coordinate": coord(1, 1)}, {"coordinate": coord(-1000, 1)}]),
        pre_roll("points[1].coordinate.bar"))
    raw("locate-frame-below-the-floor", "-96,000,001 is one frame below the start of bar -999 at 120 BPM and 48 kHz.",
        request("locate", TA, times=[{"frame": "-96000001"}]), pre_roll("times[0]"))
    raw("locate-seconds-below-the-floor", "-20,000,001/10,000 s (just below -2,000 s) is below the start of bar -999.",
        request("locate", TA, times=[{"seconds": fr(F(-20000001, 10000))}]), pre_roll("times[0]"))
    raw("locate-frame-at-the-largest-magnitude-is-below-the-floor",
        "A frame of magnitude 2^127 - 1 is within the written bound, so the refusal is the derived one: it is far below the lowest time.",
        request("locate", TA, times=[{"frame": str(-D127)}]), pre_roll("times[0]"))
    raw("locate-frame-above-the-written-bound", "A frame of magnitude 2^127 is above the written bound: unrepresentable-value at the frame.",
        request("locate", TA, times=[{"frame": str(-(D127 + 1))}]), M6.unrepresentable(VERSION, "times[0].frame").doc)
    raw("offset-target-below-the-floor", "From bar 1 back 96,000,001 frames: the target is below the start of bar -999, named at the amount that moved it.",
        request("offset", TA, items=[{"from": coord(1, 1), "by": {"amount": fr(F(-96000001)), "unit": "frames"}}]),
        pre_roll("items[0].by"))
    raw("offset-spans-target-below-the-floor", "From bar 1 back 4,001 spans: 4,000 spans (1,000 bars) is the start of bar -999, and one span more is below it.",
        request("offset", TA, items=[{"from": coord(1, 1), "by": {"amount": fr(F(-4001)), "unit": "spans"}}]),
        pre_roll("items[0].by"))
    raw("unphase-cycle-below-the-floor", "Cycle -1,001 of one bar from the origin is bar -1,000, below the floor.",
        request("unphase", TA, cycleLength=dur(1, "bars"), items=[{"cycle": "-1001", "phase": fr(F(0))}]),
        pre_roll("items[0].cycle"))
    raw("phase-anchor-frame-below-the-floor", "A phase anchor given as frame -96,000,001.",
        request("phase", TA, cycleLength=dur(1, "bars"), anchor={"frame": "-96000001"},
                points=[{"coordinate": coord(1, 1)}]), pre_roll("anchor"))
    raw("phase-point-frame-below-the-floor", "A phase point given as frame -96,000,001, after a valid point.",
        request("phase", TA, cycleLength=dur(1, "bars"), points=[{"coordinate": coord(1, 1)}, {"frame": "-96000001"}]),
        pre_roll("points[1]"))
    for text, slug in [("-0", "minus-zero"), ("+1", "plus-sign"), ("01", "leading-zero"), ("-01", "minus-leading-zero")]:
        raw(f"locate-frame-{slug}", f'The frame text "{text}" is not canonical signed text.',
            request("locate", TA, times=[{"frame": text}]), decimal_text("times[0].frame"))
    raw("locate-seconds-minus-zero", 'The seconds numerator "-0" is not canonical signed text.',
        request("locate", TA, times=[{"seconds": {"numerator": "-0", "denominator": "1"}}]),
        decimal_text("times[0].seconds.numerator"))
    raw("reexpress-frame-plus-sign", 'The reexpress frame text "+1".',
        request("reexpress", TA, points=[{"frame": "+1"}], sampleRates=[44100]), decimal_text("points[0].frame"))
    raw("window-first-frame-leading-zero", 'The window first frame "-01".',
        request("window", TA, **win("-01", "5", [2])), decimal_text("window.firstFrame"))
    raw("phase-anchor-frame-minus-zero", 'The phase anchor frame "-0".',
        request("phase", TA, cycleLength=dur(1, "bars"), anchor={"frame": "-0"}, points=[{"coordinate": coord(1, 1)}]),
        decimal_text("anchor.frame"))
    raw("reexpress-remainder-stays-unsigned", "A remainder is never signed: a negative remainder numerator is refused as before.",
        request("reexpress", TA, points=[{"frame": "5", "remainder": {"numerator": "-1", "denominator": "2"}}],
                sampleRates=[44100]),
        G.error(VERSION, "invalid-field", field="points[0].remainder.numerator", rule="decimal-text",
                message="Points[0] remainder numerator must be written as digits with no sign and no leading zeros, such as 3 or 0."))
    # The lowest window start.
    raw("window-time-below-the-lowest-start", "11 BPM at 1 Hz: the lowest first frame by exact time is -21,819; -21,820 is refused at the first frame.",
        request("window", TF, **win(-21820, -21810, [1], "time")), pre_roll("window.firstFrame"))
    raw("count-nearest-below-the-lowest-start", "By nearest frame the lowest first frame is -21,818; -21,819 is refused.",
        request("count", TF, **win(-21819, -21810, [1], "nearest-frame")), pre_roll("window.firstFrame"))
    raw("window-end-before-first-is-judged-before-the-floor", "An end before the first frame is judged first, even when the first frame is also below the floor.",
        request("window", TF, **win(-1000000, -1000001, [1])),
        error("invalid-field", "window.endFrameExclusive", rule="allowed-range",
              message="Window end frame must be at or after the first frame."))
    raw("version-0-7-is-unsupported", "A request that names 0.9 is an unsupported version, found before any field: the answer lists the eight supported versions (the probe named 0.7 until contract 0.7 made it a supported version and 0.8 from then until contract 0.8 made that one supported too, so it was retargeted to 0.9; the 0.7 build's answer to the original request is contract-0.7/grid/version-0-7-original-probe-at-0-7 and the 0.8 build's answer to the 0.8 form is contract-0.8/grid/version-0-7-original-probe-at-0-8).",
        request(None, TA, startBar=1, barCount=1, divisions=[]) | {"version": "0.9"},
        G.error("0.1", "unsupported-version", requested="0.9",
                message="Contract version 0.9 is not supported. Supported versions: " + ", ".join(SUPPORTED) + ".",
                supported=SUPPORTED))


# ============================================================================= E3 and the replay
def read_rows(record):
    """The recorded lines of a frozen record: label -> (kind, length, sha, text or None)."""
    rows = {}
    for line in (ROOT / "fixtures/compat" / f"outcomes-{record}.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cols = line.split("\t")
        rows[cols[0]] = (cols[1], int(cols[2]), cols[3], cols[-1] if cols[1] == "error" else None)
    return rows


def position_domain_refusal(text):
    """Whether a recorded error answer is a refusal of the position domain: `before-origin`, a bar or a start
    bar below 1, or a frame, seconds numerator or window bound that is not unsigned text."""
    doc = json.loads(text)
    rule, field = doc.get("rule"), doc.get("field", "")
    if rule == "before-origin":
        return True
    if rule == "positive-whole-number" and (field == "startBar" or field.endswith(".bar")):
        return True
    return rule == "decimal-text" and bool(re.search(
        r"(\.frame|\.seconds\.numerator|window\.firstFrame|window\.endFrameExclusive)$", field))


def request_of(record, label, probes):
    name = re.sub(r"^0-\d/", "", label)
    if name.startswith("probe/"):
        return probes[label]
    path = ROOT / "fixtures" / f"{name}.json"
    return json.loads(json.loads(path.read_text(encoding="utf-8"))["input"]["text"])


def build_e3():
    """The expected 0.6 answer of every recorded refusal of the position domain (E3), by the model. A line is
    keyed `record:label`; its request is the recorded one with the version changed to 0.6."""
    probe_rows = [label for label in read_rows("0-5") if label.startswith("probe/")]
    probe_requests = [json.loads(line) for line in
                      (ROOT / "fixtures/compat/generated-0-5.jsonl").read_text(encoding="utf-8").splitlines()][200:]
    assert len(probe_rows) == len(probe_requests) == 46, (len(probe_rows), len(probe_requests))
    probes = dict(zip(probe_rows, probe_requests))
    lines = []
    for record in ("0-1", "0-2", "0-3", "0-4", "0-5"):
        for label, (kind, _length, _sha, text) in read_rows(record).items():
            if kind != "error" or not position_domain_refusal(text):
                continue
            req = dict(request_of(record, label, probes))
            req["version"] = VERSION
            doc = answered(req)
            lines.append((f"{record}:{label}", doc))
    assert len(lines) == 54, len(lines)
    return lines


def e3_text(lines):
    out = ["# The expected 0.6 answer of every recorded refusal of the position domain (E3): found by scanning the",
           "# recorded error answers of the four frozen records and the 0.5 baseline. Derived by model_0_6.py; the",
           "# request is the recorded one with its version replaced by 0.6. Columns: record:label, kind, byte length",
           "# of the response text, SHA-256 of it, and for an error the full text."]
    for key, doc in lines:
        text = G.compact(doc)
        data = text.encode("utf-8")
        cols = [key, doc["kind"], str(len(data)), hashlib.sha256(data).hexdigest()]
        if doc["kind"] == "error":
            cols.append(text)
        out.append("\t".join(cols))
    return "\n".join(out) + "\n"


# ============================================================================= assembly
def build_all():
    if not FIXTURES:
        build_grid()
        build_resolve()
        build_reexpress()
        build_locate()
        build_offset()
        build_window_and_count()
        build_cycles()
        build_raw()
    return FIXTURES


def render(f):
    return G.raw_text(f) if f["folder"] == "raw" else G.result_text(f)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def check_probe_bytes():
    """The retargeted-probe fixture carries the exact request bytes of the 0.5 probe that named 0.6: their
    SHA-256 is the one the frozen baseline recorded for contract-0.5/raw/tempo-ratio-at-0-6."""
    rows = [line.split("\t") for line in (ROOT / "fixtures/compat/outcomes-0-5.tsv").read_text().splitlines()
            if line.startswith("c05/raw/tempo-ratio-at-0-6\t")]
    assert len(rows) == 1
    digest = sha256(G.compact(G5.grid_text("0.6", "400/3")).encode("utf-8"))
    assert digest == rows[0][4], (digest, rows[0][4])


def main():
    build_all()
    check_probe_bytes()
    written = {}
    for f in FIXTURES:
        path = f"{OUT}/{f['folder']}/{f['name']}.json"
        target = ROOT / path
        target.parent.mkdir(parents=True, exist_ok=True)
        data = render(f).encode("utf-8")
        target.write_bytes(data)
        written[path] = sha256(data)
    e3 = e3_text(build_e3()).encode("utf-8")
    (ROOT / OUT / "e3-expected.tsv").write_bytes(e3)
    written[f"{OUT}/e3-expected.tsv"] = sha256(e3)
    lines = {f"fixtures/derivation/{s}": sha256((HERE / s).read_bytes())
             for s in ("model.py", "model_0_5.py", "model_0_6.py", "generate_fixtures.py",
                       "generate_fixtures_0_5.py", "generate_fixtures_0_6.py")}
    lines.update(written)
    (HERE / "MANIFEST-0.6.sha256").write_text("".join(f"{h}  {p}\n" for p, h in sorted(lines.items())),
                                              encoding="utf-8")
    counts = {}
    for f in FIXTURES:
        counts[f["folder"]] = counts.get(f["folder"], 0) + 1
    print("fixtures:", dict(sorted(counts.items())), "total", len(FIXTURES))
    print("bytes:", sum(len(render(f).encode()) for f in FIXTURES) + len(e3))


if __name__ == "__main__":
    main()
