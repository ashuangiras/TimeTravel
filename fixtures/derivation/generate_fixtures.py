"""Derive the TimeTravel 0.4 fixtures from the independent exact model (model.py).

    python3 fixtures/derivation/generate_fixtures.py

Writes (relative to the repository root, and nowhere else):
  * 111 new fixture files: fixtures/window (31), count (13), phase (12), unphase (6),
    coincidence (11) and raw (38);
  * the two changed raw fixtures, version-99-0 and unsupported-version-0-9;
  * fixtures/derivation/MANIFEST.sha256 (SHA-256 of the three scripts and of every file above).

Every request value and every expected document is computed by model.py, never typed by hand and
never taken from the engine. The only literals are the prose of the descriptions and the error
messages (recorded in MESSAGES.md). Standard library only; not run by scripts/check.sh.
"""
import hashlib
import json
import sys
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from model import (BAR_LIMIT, C, D127, FR, ORIGIN, SEC, TL, coincidence_doc, compact,  # noqa: E402
                   count_cut, count_doc, dur, endpoint, fl, fr, inst_json, phase_doc,
                   unphase_doc, window_doc)

ROOT = HERE.parents[1]                      # fixtures/derivation -> repository root
DERIVATION = "fixtures/derivation"

# ----------------------------------------------------------------------------- timelines (contract 6)
TA = TL("120", "quarter", 4, 4, [1, 1, 1, 1], 48000)
TB = TL("128", "quarter", 4, 4, [1, 1, 1, 1], 44100)
TC = TL("120", "quarter", 7, 8, [2, 2, 3], 48000)
TE = TL("128", "quarter", 7, 8, [2, 2, 3], 44100)
TF = TL("130", "quarter", 4, 4, [1, 1, 1, 1], 48000)
TG = TL("120", "quarter", 10, 8, [2, 3, 2, 3], 48000)
TW = TL("60", "quarter", 4, 4, [1, 1, 1, 1], 1_000_000)

LA = int(TA.end_of_last_bar())             # a whole number: 96,960,000,000
CAP = 200_000

# ----------------------------------------------------------------------------- messages (MESSAGES.md)
M_UNKNOWN_FIELD = "The request has a field the {} operation does not define: {}."
M_POSITIONS_WINDOW = "This window would produce more than 200000 positions."
S_POSITIONS_WINDOW = "Use a shorter window, fewer divisions or a coarser division, or ask for the count."
M_POSITIONS_GRID = "This request would produce more than 200000 positions."
S_POSITIONS_GRID = "Use a narrower range, fewer subdivision rows or a coarser division."
M_UNREPRESENTABLE = "A required exact value is too large to represent."
OPS_04 = ("Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, "
          "coincidence, window or count.")
OPS_03 = "Operation must be one of grid, resolve, reexpress, locate or offset."
OPS_02 = "Operation must be one of grid, resolve or reexpress."
M_UNKNOWN_V1 = "The request has a field this version does not define: operation."


# ----------------------------------------------------------------------------- builders
def js(x):
    s = json.dumps(x, ensure_ascii=False)
    assert s.isascii(), s
    return s


def request(op, tl, version="0.4", **fields):
    r = {"version": version}
    if op is not None:
        r["operation"] = op
    r.update(tl.json())
    r.update(fields)
    return r


def wreq(op, tl, a, b, divs, assign=None, rounding=False):
    f = {"window": {"firstFrame": str(a), "endFrameExclusive": str(b)}, "divisions": list(divs)}
    if assign is not None:
        f["assign"] = assign
    if rounding:
        f["frameRounding"] = "nearest"
    return request(op, tl, **f)


def error(version, code, field=None, rule=None, limit=None, message="", suggestion=None,
          requested=None, supported=None):
    """An error document with the key order the engine writes."""
    d = {"kind": "error", "version": version}
    if requested is not None:
        d["requestedVersion"] = requested
    d["code"] = code
    if field is not None:
        d["field"] = field
    if rule is not None:
        d["rule"] = rule
    if limit is not None:
        d["limit"] = {"name": limit[0], "value": limit[1]}
    d["message"] = message
    if suggestion is not None:
        d["suggestion"] = suggestion
    if supported is not None:
        d["supportedVersions"] = supported
    return d


def invalid(field, rule, message, version="0.4"):
    return error(version, "invalid-field", field=field, rule=rule, message=message)


def limit_at(field, name, value, message, version="0.4"):
    return error(version, "limit-exceeded", field=field, limit=(name, str(value)), message=message)


def unrepresentable(field):
    return error("0.4", "unrepresentable-value", field=field, rule="exact-value-bound",
                 limit=("exact-integer-magnitude", str(D127)), message=M_UNREPRESENTABLE)


def window_over_cap():
    return error("0.4", "limit-exceeded", limit=("positions", str(CAP)), message=M_POSITIONS_WINDOW,
                 suggestion=S_POSITIONS_WINDOW)


FIXTURES = []                   # every fixture, in a stable order
_names = set()


def add(folder, name, description, req, expected):
    assert name not in _names, name
    _names.add(name)
    assert description.isascii() and name.isascii()
    FIXTURES.append({"folder": folder, "name": name, "description": description,
                     "request": req, "expected": expected})


def add_raw(name, description, req, expected):
    add("raw", name, description, req, expected)


def result_text(f):
    """A result fixture in the layout of the existing ones (one position or point a line)."""
    lines = ["{", f'  "name": {js(f["name"])},', f'  "description": {js(f["description"])},',
             f'  "request": {compact(f["request"])},', '  "expected": {']
    items = list(f["expected"].items())
    for i, (k, v) in enumerate(items):
        comma = "," if i < len(items) - 1 else ""
        if isinstance(v, list) and v and isinstance(v[0], dict):
            lines.append(f"    {js(k)}: [")
            for j, e in enumerate(v):
                lines.append("      " + compact(e) + ("," if j < len(v) - 1 else ""))
            lines.append("    ]" + comma)
        else:
            lines.append(f"    {js(k)}: {compact(v)}{comma}")
    lines += ["  }", "}"]
    return "\n".join(lines) + "\n"


def _inline_dict(d):
    return "{ " + ", ".join(f"{js(k)}: {js(v)}" for k, v in d.items()) + " }"


def raw_text(f):
    """A raw-input fixture in the layout of the existing ones."""
    e = f["expected"]
    first = [f"{js(k)}: {js(e[k])}" for k in ("kind", "version", "requestedVersion", "code", "field", "rule")
             if k in e]
    rows = [", ".join(first) + ("," if len(e) > len(first) else "")]
    rest = []
    if "limit" in e:
        rest.append(f'"limit": {_inline_dict(e["limit"])},')
    msg = f'"message": {js(e["message"])}'
    if "supportedVersions" in e:
        msg += f', "supportedVersions": {js(e["supportedVersions"])}'
    if "suggestion" in e:
        msg += ","
    rest.append(msg)
    if "suggestion" in e:
        rest.append(f'"suggestion": {js(e["suggestion"])}')
    pad = " " * 16
    body = rows[0] + "".join("\n" + pad + r for r in rest)
    text = compact(f["request"])
    lines = ["{", f'  "name": {js(f["name"])},', f'  "description": {js(f["description"])},',
             f'  "input": {{ "text": {js(text)} }},', f'  "expected": {{ {body} }}', "}"]
    return "\n".join(lines) + "\n"


# ============================================================================= window and count
def build_window_and_count():
    W = "window"

    def win(name, desc, tl, a, b, divs, assign=None, rounding=False):
        a_ = assign or "time"
        add(W, name, desc, wreq("window", tl, a, b, divs, assign, rounding),
            window_doc(tl, divs, a, b, a_, rounding))

    win("window-512-frame-block",
        "TB, divisions [4], frameRounding nearest, frames [5120, 5632): one tick, (1,1,1/4), between frames.",
        TB, 5120, 5632, [4], rounding=True)
    for suffix, a, b in [("first", 3600, 4800), ("second", 4800, 6000), ("whole", 3600, 6000)]:
        win(f"window-adjacent-blocks-tile-{suffix}",
            f"TA, divisions [5, 6], frames [{a}, {b}): adjacent blocks tile; the tick on the shared bound "
            "(frame 4,800) is in the later block only.", TA, a, b, [5, 6])
    for assign in ("time", "nearest-frame"):
        for suffix, a, b in [("first", 82176, 82688), ("second", 82688, 83200)]:
            win(f"window-assign-by-nearest-frame-{assign}-{suffix}",
                f"TB, divisions [1], assign {assign}, frames [{a}, {b}): bar 2 starts between frames, at "
                "82,687 + 1/2; each window is empty or holds that one tick, never both, never neither.",
                TB, a, b, [1], assign=assign if assign != "time" else "time")
    win("window-over-a-bar-line-in-7-8",
        "TC, divisions [2, 3], frames [83000, 85000): only the start of bar 2 (frame 84,000) falls inside.",
        TC, 83000, 85000, [2, 3])
    win("window-inside-a-bar-too-dense-for-a-grid",
        "TW, division 250,000 (a step of 4 frames): a bar holds a million positions, which a grid request "
        "refuses, but this 20-frame window holds five.", TW, 999990, 1000010, [250000])
    win("window-empty", "TA, divisions [1], frames [5000, 5000): an empty window is valid and holds nothing.",
        TA, 5000, 5000, [1])
    win("window-at-the-origin-nearest-frame",
        "TA, divisions [1], assign nearest-frame, frames [0, 24000): the origin tick is in the first bin.",
        TA, 0, 24000, [1], assign="nearest-frame")
    win("window-at-the-origin-time",
        "TA, divisions [1], assign time, frames [1, 24001): the origin tick is before the window; the "
        "next span start is in it.", TA, 1, 24001, [1], assign="time")
    win("window-skips-an-unavailable-division",
        "TC, division 30,000, frames [47,990, 48,010): the window touches spans 2 and 3; the division is "
        "unavailable in span 2 only (listed), and span 1, which the window does not touch, is not listed.",
        TC, 47990, 48010, [30000])
    win("window-last-tick-at-the-end-of-the-timeline",
        "TA, division 24,000, assign time, the last two frames of the timeline (the endpoint is the end "
        "of bar 1,010,000, a whole number): the last tick is one frame before the end.",
        TA, LA - 2, LA, [24000], assign="time")
    for assign, parts in [("time", [(LA - 2, LA - 1), (LA - 1, LA)]),
                          ("nearest-frame", [(LA - 2, LA - 1), (LA - 1, LA), (LA, LA + 1)])]:
        for i, (a, b) in enumerate(parts, 1):
            win(f"window-terminal-tiles-{assign}-{i}",
                f"TA, division 24,000, assign {assign}, one frame at the end of the timeline (tile {i}); "
                "the tiles together are the ticks of the last-tick fixture, with no gap and no duplicate."
                + (" The last bin straddles the end and is legal and empty." if (a, b) == (LA, LA + 1) else ""),
                TA, a, b, [24000], assign=assign)
    win("window-terminal-nearest-whole",
        "TA, division 24,000, assign nearest-frame, frames to the endpoint: equal to the three tiles together.",
        TA, LA - 2, LA + 1, [24000], assign="nearest-frame")
    n = fl(TF.end_of_last_bar())
    win("window-last-tick-fractional-end-time",
        "TF (130 BPM, 4/4, 48 kHz): the end of the timeline is not a whole frame. Assign time, ending at "
        "the endpoint (the end rounded up): the last two ticks, the last about 1.00004 frames before the end.",
        TF, n - 2, endpoint(TF, "time"), [22153], assign="time")
    win("window-last-tick-fractional-end-nearest-frame",
        "TF, division 22,153, assign nearest-frame, ending at its endpoint (the end plus 1/2, rounded up): "
        "the same two ticks, with their nearest frames.",
        TF, endpoint(TF, "nearest-frame") - 3, endpoint(TF, "nearest-frame"), [22153], assign="nearest-frame")
    win("window-two-ticks-in-one-sample",
        "TA, divisions [24000, 23999], frames [1, 2): two distinct exact ticks that round to one sample "
        "are two positions.", TA, 1, 2, [24000, 23999])
    win("window-one-bar-divisions-5-6",
        "TA, divisions [5, 6], bar 5 (frames [384000, 480000)): 40 positions, the shared span starts once.",
        TA, 384000, 480000, [5, 6])
    for assign in ("nearest-frame", "time"):
        for suffix, a, b in [("first", 82684, 82688), ("second", 82688, 82692)]:
            win(f"window-bar-line-dense-bins-{assign}-{suffix}",
                f"TB, division 20,000 (a step a little over one frame), assign {assign}, a four-frame bin "
                "next to the bar-2 line, which is at 82,687 + 1/2: the downbeat is in the bin of its nearest "
                "frame under nearest-frame and in the bin of its floor frame under time.",
                TB, a, b, [20000], assign=assign)
    win("window-covering-bar-1-by-time",
        "TB, divisions [4], assign time, [0, 82688): the covering window of the exact bar 1 holds its 16 "
        "ticks and, last, the bar-2 downbeat at 82,687 + 1/2, which a caller filters out by exact time.",
        TB, 0, 82688, [4], assign="time")
    win("window-covering-bar-2-by-time",
        "TB, divisions [4], assign time, [82687, 165375): the covering window of the exact bar 2, from the "
        "downbeat at 82,687 + 1/2; the exact-time filter drops nothing.", TB, 82687, 165375, [4], assign="time")

    # ---- count
    K = "count"

    def cnt(name, desc, tl, a, b, divs, assign=None):
        f = {"window": {"firstFrame": str(a), "endFrameExclusive": str(b)}, "divisions": list(divs)}
        if assign is not None:
            f["assign"] = assign
        add(K, name, desc, request("count", tl, **f), count_doc(tl, divs, a, b, assign or "time"))

    cnt("count-a-bar-the-window-refuses",
        "TW, division 250,000, one bar: the count is a million, though the window of this request is refused "
        "(positions limit).", TW, 0, 4_000_000, [250000])
    cnt("count-without-expanding",
        "TW, divisions [1000000, 250000, 3], a million bars: counted without expanding any position.",
        TW, 0, 4_000_000_000_000, [1000000, 250000, 3])
    cnt("count-no-division-available",
        "TA, division 24,001: the step is shorter than a frame in every span, so the count is 0 and "
        "unavailableSpans says why.", TA, 0, 96000, [24001])
    cnt("count-empty-window", "TA, divisions [1], frames [5000, 5000): the count of an empty window is 0.",
        TA, 5000, 5000, [1])
    cnt("count-assign-nearest-frame-boundary",
        "TB, divisions [1], assign nearest-frame, frames [82688, 83200): the tick at 82,687 + 1/2 is counted "
        "here by its nearest frame; assign time counts 0 for the same frames.", TB, 82688, 83200, [1],
        assign="nearest-frame")
    cnt("count-covering-bar-1-by-time",
        "TB, divisions [4], assign time, [0, 82688): the covering window counts the bar-2 downbeat too.",
        TB, 0, 82688, [4], assign="time")
    cnt("count-two-ticks-in-one-sample",
        "TA, divisions [24000, 23999], frames [1, 2): two distinct exact ticks, one sample.",
        TA, 1, 2, [24000, 23999])
    cnt("count-8-bars-divisions-5-6", "TA, divisions [5, 6], 8 bars: 40 distinct ticks a bar, span starts once.",
        TA, 0, 8 * 96000, [5, 6])
    cnt("count-32-bars-divisions-5-6", "TA, divisions [5, 6], 32 bars.", TA, 0, 32 * 96000, [5, 6])
    cnt("count-at-the-materialization-cap",
        "TA, divisions [5, 6], 5,000 bars: exactly 200,000 ticks, the most a window can return.",
        TA, 0, 5000 * 96000, [5, 6])
    cnt("count-just-above-the-cap",
        "TA, divisions [5, 6], 5,001 bars: above the cap, where the window is refused, the count answers.",
        TA, 0, 5001 * 96000, [5, 6])
    cnt("count-terminal-time", "TA, division 24,000, assign time, the last two frames of the timeline.",
        TA, LA - 2, LA, [24000], assign="time")
    cnt("count-terminal-nearest-whole",
        "TA, division 24,000, assign nearest-frame, to the endpoint.", TA, LA - 2, LA + 1, [24000],
        assign="nearest-frame")


# ============================================================================= phase, unphase
def build_phase_and_unphase():
    P = "phase"

    def ph(name, desc, tl, amount, unit, insts, anchor=None):
        f = {"cycleLength": dur(amount, unit)}
        if anchor is not None:
            f["anchor"] = inst_json(anchor)
        f["points"] = [inst_json(i) for i in insts]
        add(P, name, desc, request("phase", tl, **f),
            phase_doc(tl, amount, unit, anchor or ORIGIN, insts))

    ph("phase-three-beat-cycle-in-4-4",
       "TA, a cycle of 3 beat spans: instants (1,1,0), (1,4,0) and (2,2,1/2); a boundary belongs to the later cycle.",
       TA, F(3), "spans", [C(1, 1), C(1, 4), C(2, 2, F(1, 2))])
    ph("phase-cycle-between-frames",
       "TB, a cycle of 1/1000 second (44.1 frames): the cycle length is between frames.",
       TB, F(1, 1000), "seconds", [C(1, 1, F(1, 5))])
    ph("phase-dotted-quarter-over-7-8",
       "TC (7/8 as 2+2+3), a cycle of 3/8 whole notes (36,000 frames) from the origin.",
       TC, F(3, 8), "whole-notes", [C(2, 1), C(4, 1)])
    ph("phase-dotted-quarter-with-anchor",
       "The same cycle with the anchor at (1,2,0): an instant before the anchor has a negative cycle index.",
       TC, F(3, 8), "whole-notes", [C(2, 1), C(4, 1), C(1, 1)], anchor=C(1, 2))
    ph("phase-span-cycle-uneven-meter",
       "TC, a cycle of 1 span in an uneven meter: no cycle summary (not a supported case); span progress.",
       TC, F(1), "spans", [C(1, 3, F(1, 2))])
    ph("phase-two-span-cycle-in-2-3-2-3",
       "TG (10/8 as 2+3+2+3), a cycle of 2 spans: every such cycle is 60,000 frames from any anchor, but "
       "the case is not a supported one, so there is no cycle summary. Span progress, not elapsed time.",
       TG, F(2), "spans", [C(1, 2), C(1, 3), C(1, 4, F(1, 2)), C(2, 1)])
    ph("phase-two-span-cycle-in-2-3-2-3-as-frames",
       "The same instants with a cycle of 60,000 frames (a supported case): the cycle summary is present "
       "and the phases are elapsed-time phases, different from span progress at the same instants.",
       TG, F(60000), "frames", [C(1, 2), C(1, 3), C(1, 4, F(1, 2)), C(2, 1)])
    ph("phase-bar-cycle-counted-in-spans",
       "TC, a cycle of 3 spans (one bar here, a whole bar's worth of spans, so the summary is present): "
       "span progress; a bar cycle measured in time would give different phases for the same instants.",
       TC, F(3), "spans", [C(1, 3, F(1, 2)), C(2, 1), C(2, 3)])
    ph("phase-loop-of-82687-and-a-half-frames",
       "TB, a cycle of 1 bar (82,687.5 frames): the loop is 2 cycles of 165,375 frames; boundaries between "
       "frames give exact phases, and the downbeat at 82,687 + 1/2 is cycle 1, phase 0.",
       TB, F(1), "bars", [FR(0), FR(82687), FR(82688), FR(165374), FR(165375), FR(165376), FR(82687, F(1, 2))])
    ph("phase-just-below-one-and-at-the-boundary",
       "TA, a cycle of 1 bar: the frame before the boundary has phase just below 1, the boundary is "
       "phase 0 of the next cycle; the phase is never 1.", TA, F(1), "bars", [FR(95999), FR(96000), FR(96001)])
    ph("phase-negative-cycles",
       "TA, a cycle of 1 bar anchored at (2,1,0): instants before the anchor have negative cycle indices.",
       TA, F(1), "bars", [FR(0), FR(48000), FR(96000), FR(192000)], anchor=C(2, 1))
    ph("phase-instant-as-seconds",
       "TB, a cycle of 1 whole note, an instant given as seconds (1/2 second is frame 22,050).",
       TB, F(1), "whole-notes", [SEC(F(1, 2))])

    U = "unphase"

    def up(name, desc, tl, amount, unit, items, anchor=None, divs=None, rounding=False):
        f = {"cycleLength": dur(amount, unit)}
        if anchor is not None:
            f["anchor"] = inst_json(anchor)
        f["items"] = [{"cycle": str(c), "phase": fr(p)} for c, p in items]
        if divs is not None:
            f["divisions"] = list(divs)
        if rounding:
            f["frameRounding"] = "nearest"
        add(U, name, desc, request("unphase", tl, **f),
            unphase_doc(tl, amount, unit, anchor or ORIGIN, items, divs or (), rounding))

    up("unphase-loop-does-not-drift",
       "TB, frameRounding nearest, a cycle of 1 bar (82,687.5 frames), phase 0 of cycles up to 1,009,999: "
       "every position is derived from the exact anchor, so none drifts; rounding a loop to whole frames "
       "would be hundreds of thousands of frames late at the end.",
       TB, F(1), "bars", [(k, F(0)) for k in (0, 1, 2, 3, 10, 1000, 1009999)], rounding=True)
    up("unphase-inverse-of-phase-three-beat",
       "TA, a cycle of 3 spans: the inverse of the three-beat phase fixture.",
       TA, F(3), "spans", [(0, F(0)), (1, F(0)), (1, F(5, 6))])
    up("unphase-inverse-of-phase-loop",
       "TB, a cycle of 1 bar: the inverse of the loop phase fixture, at instants between frames.",
       TB, F(1), "bars", [(1, F(1, 165375)), (2, F(0)), (1, F(0))])
    up("unphase-negative-cycle",
       "TA, a cycle of 1 bar anchored at (2,1,0): cycle -1, phase 1/2 is within the timeline.",
       TA, F(1), "bars", [(-1, F(1, 2))], anchor=C(2, 1))
    up("unphase-span-cycle-uneven-meter",
       "TC, a cycle of 2 spans: the cycles are 48,000, 60,000 and 60,000 frames long, then the pattern "
       "repeats, so there is no cycle summary.",
       TC, F(2), "spans", [(0, F(1, 2)), (1, F(0)), (1, F(1, 2)), (2, F(0)), (3, F(0)), (4, F(0))])
    up("unphase-sevenths-of-a-bar-reach-division-7",
       "TB, division 7, frameRounding nearest, a cycle of 1/7 bar: every cycle start is a tick of "
       "division 7.", TB, F(1, 7), "bars", [(k, F(0)) for k in range(8)], divs=[7], rounding=True)


# ============================================================================= coincidence
def build_coincidence():
    K = "coincidence"

    def co(name, desc, tl, cycles, count=None, anchor=None, rounding=False):
        f = {"cycleLengths": [dur(a, u) for a, u in cycles]}
        if anchor is not None:
            f["anchor"] = inst_json(anchor)
        if count is not None:
            f["count"] = count
        if rounding:
            f["frameRounding"] = "nearest"
        add(K, name, desc, request("coincidence", tl, **f),
            coincidence_doc(tl, cycles, anchor or ORIGIN, 3 if count is None else count, (), rounding))

    co("coincidence-3-against-4", "TA, cycles of 1/3 bar and 1/4 bar: they meet every bar.",
       TA, [(F(1, 3), "bars"), (F(1, 4), "bars")], count=3)
    co("coincidence-two-thirds-and-three-quarters-of-a-bar",
       "TA, cycles of 2/3 bar and 3/4 bar: the period is 6 bars.",
       TA, [(F(2, 3), "bars"), (F(3, 4), "bars")])
    co("coincidence-half-second-and-beat-at-128",
       "TB, cycles of 1/2 second and 1 span (the spans are equal): both lengths between frames.",
       TB, [(F(1, 2), "seconds"), (F(1), "spans")])
    co("coincidence-between-frames",
       "TB, frameRounding nearest, cycles of 3 spans and 1 bar: the second point is at 248,062 + 1/2.",
       TB, [(F(3), "spans"), (F(1), "bars")], rounding=True)
    co("coincidence-spans-in-7-8-whole-bars",
       "TC (spans of different lengths), cycles of 2 and 3 spans, all in spans: the period is a whole number "
       "of bars, so it is also reported in frames.", TC, [(F(2), "spans"), (F(3), "spans")])
    co("coincidence-spans-in-7-8-not-whole-bars",
       "TC, cycles of 2 and 4 spans: the period is 4 spans, not whole bars, so there is no period in frames.",
       TC, [(F(2), "spans"), (F(4), "spans")], count=3)
    co("coincidence-period-only", "TA, cycles of 1/3 and 1/4 bar, count 0: the period alone, no points.",
       TA, [(F(1, 3), "bars"), (F(1, 4), "bars")], count=0)
    co("coincidence-from-an-anchor",
       "TA, cycles of 8,000 and 12,000 frames from the anchor (1,2,0): the anchor is the first occurrence.",
       TA, [(F(8000), "frames"), (F(12000), "frames")], anchor=C(1, 2))
    co("coincidence-period-beyond-the-timeline-count-0",
       "TA, one cycle of 2,000,000 bars (longer than the timeline), count 0: the period alone, though the "
       "next occurrence lies outside the timeline.", TA, [(F(2_000_000), "bars")], count=0)
    co("coincidence-period-beyond-the-timeline-count-1",
       "The same cycle with count 1: the one point is the anchor, the first occurrence.",
       TA, [(F(2_000_000), "bars")], count=1)
    co("coincidence-spans-and-time-in-even-spans",
       "TA (all spans equal), cycles of 1 span and 1/2 second: no unit-mix, because a span is a constant "
       "number of frames here.", TA, [(F(1), "spans"), (F(1, 2), "seconds")])


# ============================================================================= raw inputs
def build_raw():
    def rreq(op, tl, **f):
        return request(op, tl, **f)

    W_END = "Window end frame is past the end of bar 1010000."
    bar_end = lambda: limit_at("window.endFrameExclusive", "bar-number", BAR_LIMIT, W_END)

    # ---- window and count
    add_raw("window-end-before-first", "TA, a window whose end is before its first frame.",
            wreq("window", TA, 4800, 4000, [5, 6]),
            invalid("window.endFrameExclusive", "allowed-range", "Window end frame must be at or after the first frame."))
    add_raw("window-beyond-the-endpoint-time",
            "TA, assign time, one frame beyond the endpoint (the end of the timeline, a whole number).",
            wreq("window", TA, LA - 2, endpoint(TA, "time") + 1, [24000], assign="time"), bar_end())
    add_raw("window-beyond-the-endpoint-nearest-frame",
            "TA, assign nearest-frame, one frame beyond its endpoint (the end plus one frame).",
            wreq("window", TA, LA - 2, endpoint(TA, "nearest-frame") + 1, [24000], assign="nearest-frame"), bar_end())
    add_raw("window-beyond-the-endpoint-fractional-end",
            "TF, assign time, one frame beyond the endpoint (the fractional end rounded up); the same window "
            "under nearest-frame is valid.",
            wreq("window", TF, fl(TF.end_of_last_bar()) - 2, endpoint(TF, "time") + 1, [22153], assign="time"), bar_end())
    add_raw("count-beyond-the-endpoint-time", "The window-beyond-the-endpoint-time request, as count.",
            wreq("count", TA, LA - 2, endpoint(TA, "time") + 1, [24000], assign="time"), bar_end())
    add_raw("count-beyond-the-endpoint-nearest-frame",
            "The window-beyond-the-endpoint-nearest-frame request, as count.",
            wreq("count", TA, LA - 2, endpoint(TA, "nearest-frame") + 1, [24000], assign="nearest-frame"), bar_end())
    add_raw("window-assign-not-allowed", "An assign that is not time or nearest-frame.",
            wreq("window", TA, 0, 4800, [5, 6], assign="floor"),
            invalid("assign", "allowed-value", "Assign must be one of time or nearest-frame."))
    r = wreq("window", TA, 0, 4800, [5, 6])
    r["window"]["firstFrame"] = "-1"
    add_raw("window-first-frame-sign", "A first frame written with a sign.", r,
            invalid("window.firstFrame", "decimal-text",
                    "Window first frame must be written as digits with no sign and no leading zeros, such as 3 or 0."))
    assert count_cut(TA, [6], 0, 800_000_001) == CAP + 1
    add_raw("window-one-beyond-the-positions-limit",
            "TA, division 6, [0, 800000001): 200,001 positions, one beyond the limit (a window of 200,000 is valid).",
            wreq("window", TA, 0, 800_000_001, [6]), window_over_cap())
    add_raw("window-control-grid-for-the-bar-is-refused",
            "TW, a 0.4 grid request (operation omitted) for the one bar that the window fixture "
            "window-inside-a-bar-too-dense-for-a-grid succeeds inside: the grid refuses the whole bar.",
            request(None, TW, startBar=1, barCount=1, divisions=[250000]),
            error("0.4", "limit-exceeded", limit=("positions", str(CAP)), message=M_POSITIONS_GRID,
                  suggestion=S_POSITIONS_GRID))
    r = wreq("window", TA, 0, 4800, [5, 6])
    r["startBar"] = 1
    add_raw("window-with-grid-field", "A window request carrying startBar, which belongs to grid.", r,
            invalid("startBar", "unknown-field", M_UNKNOWN_FIELD.format("window", "startBar")))
    assert count_cut(TA, [5, 6], 0, 5001 * 96000) == CAP + 40
    add_raw("window-5001-bars-over-the-cap",
            "TA, divisions [5, 6], 5,001 bars: 200,040 positions. The same request as count is answered by "
            "count-just-above-the-cap.", wreq("window", TA, 0, 5001 * 96000, [5, 6]), window_over_cap())
    r = wreq("count", TA, 0, 4800, [5, 6])
    r["frameRounding"] = "nearest"
    add_raw("count-with-frame-rounding", "A count request carrying frameRounding, which count does not define.", r,
            invalid("frameRounding", "unknown-field", M_UNKNOWN_FIELD.format("count", "frameRounding")))

    # ---- phase
    def preq(cycle, points=None):
        return rreq("phase", TA, cycleLength=cycle, points=points if points is not None else [inst_json(FR(0))])

    add_raw("phase-zero-cycle", "A cycle length of 0 bars.", preq(dur(0, "bars")),
            invalid("cycleLength.amount", "greater-than-zero", "Cycle length amount must be greater than zero."))
    c = dur(1, "bars")
    c["amount"]["numerator"] = "-1"
    add_raw("phase-negative-cycle", "A cycle length written with a sign.", preq(c),
            invalid("cycleLength.amount.numerator", "decimal-text",
                    "Cycle length amount numerator must be written as digits with no sign and no leading zeros, "
                    "such as 3 or 0."))
    add_raw("phase-unit-not-allowed", "A cycle length unit that is not defined.", preq(dur(1, "beats")),
            invalid("cycleLength.unit", "allowed-value",
                    "Cycle length unit must be one of frames, seconds, whole-notes, bars or spans."))
    add_raw("phase-instant-item-form", "An instant naming both frame and seconds.",
            preq(dur(1, "bars"), [{"frame": "0", "seconds": fr(1)}]),
            invalid("points[0]", "item-form",
                    "Points[0] must use one form: a coordinate, a frame with an optional remainder, or seconds."))
    add_raw("phase-instant-beyond-the-last-bar",
            "TE: the first frame of bar 1,010,001 has no coordinate.",
            rreq("phase", TE, cycleLength=dur(1, "bars"), points=[inst_json(FR(int(TE.end_of_last_bar())))]),
            limit_at("points[0]", "bar-number", BAR_LIMIT, "Points[0] is in a bar above 1010000."))
    add_raw("phase-cycle-index-beyond-bound",
            "TA, a cycle of 1/(2^127 - 1) frames: the cycle index of frame 96,000 is about 1.6 x 10^43, "
            "beyond the exact-value bound.",
            rreq("phase", TA, cycleLength={"amount": {"numerator": "1", "denominator": str(D127)}, "unit": "frames"},
                 points=[inst_json(FR(96000))]), unrepresentable("points[0]"))

    # ---- unphase
    def ureq(items, cycle=None):
        return rreq("unphase", TA, cycleLength=cycle or dur(1, "bars"), items=items)

    item = lambda c, p: {"cycle": str(c), "phase": fr(p)}
    add_raw("unphase-phase-one", "A phase of 1/1: it is phase 0 of the next cycle.", ureq([item(0, F(1))]),
            invalid("items[0].phase", "allowed-range", "Items[0] phase must be at least 0 and less than 1."))
    add_raw("unphase-phase-negative", "A phase written with a sign.",
            ureq([{"cycle": "0", "phase": {"numerator": "-1", "denominator": "2"}}]),
            invalid("items[0].phase.numerator", "decimal-text",
                    "Items[0] phase numerator must be written as digits with no sign and no leading zeros, such as 3 or 0."))
    add_raw("unphase-cycle-plus-sign", "A cycle index written with a plus sign.",
            ureq([{"cycle": "+1", "phase": fr(0)}]),
            invalid("items[0].cycle", "decimal-text",
                    "Items[0] cycle must be written as digits with an optional minus sign, no leading zeros, "
                    "such as 3, 0 or -3."))
    add_raw("unphase-missing-phase", "An item with only a cycle.", ureq([{"cycle": "0"}]),
            invalid("items[0].phase", "required", "Items[0] is missing phase."))
    add_raw("unphase-before-origin", "TA, 1-bar cycles from the origin: cycle -1, phase 1/2 is before the origin.",
            ureq([item(-1, F(1, 2))]),
            invalid("items[0].cycle", "before-origin", "Items[0] cycle lands before the start of bar 1."))
    add_raw("unphase-bar-beyond-the-limit",
            "TA, 1-bar cycles from the origin: cycle 1,010,000 is bar 1,010,001 (cycle 1,009,999 is valid).",
            ureq([item(1010000, F(0))]),
            limit_at("items[0].cycle", "bar-number", BAR_LIMIT, "Items[0] cycle lands in a bar above 1010000."))

    # ---- coincidence
    def creq(cycles, tl=TA, **f):
        return rreq("coincidence", tl, cycleLengths=[dur(a, u) for a, u in cycles], **f)

    add_raw("coincidence-no-cycles", "An empty cycleLengths.", creq([]),
            invalid("cycleLengths", "allowed-range", "Cycle lengths must list at least one length."))
    add_raw("coincidence-too-many-cycles", "Seventeen cycle lengths, one beyond the limit.",
            creq([(F(1), "bars")] * 17),
            limit_at("cycleLengths", "cycles-per-request", 16, "The request lists more than 16 cycle lengths."))
    add_raw("coincidence-count-over-limit", "A count of 1,001, one beyond the limit.", creq([(F(1), "bars")], count=1001),
            limit_at("count", "coincidence-count", 1000, "Count is above the limit of 1000."))
    add_raw("coincidence-count-negative", "A count of -1.", creq([(F(1), "bars")], count=-1),
            invalid("count", "allowed-range", "Count must be from 0 to 1000."))
    add_raw("coincidence-zero-cycle", "A cycle length of 0 frames.", creq([(F(0), "frames")]),
            invalid("cycleLengths[0].amount", "greater-than-zero", "Cycle lengths[0] amount must be greater than zero."))
    add_raw("coincidence-unit-mix",
            "TC (spans of different lengths): spans mixed with seconds is a 0.4 scope choice, refused at the "
            "first entry whose kind differs from the first.",
            creq([(F(1), "spans"), (F(1, 2), "seconds")], tl=TC),
            invalid("cycleLengths[1].unit", "unit-mix",
                    "Cycle lengths[1] unit cannot mix spans with another unit when the beat spans are not all equal."))
    add_raw("coincidence-period-beyond-bound",
            "TA, cycles of 10^20 + 39 and 10^20 + 129 frames (both prime): the period, about 10^40, is above "
            "2^127 - 1.", creq([(F(10 ** 20 + 39), "frames"), (F(10 ** 20 + 129), "frames")]),
            unrepresentable("cycleLengths"))
    add_raw("coincidence-point-beyond-the-last-bar",
            "TA, one cycle of 2,000 bars, count 506: point 505 is in bar 1,010,001 (count 505 is valid).",
            creq([(F(2000), "bars")], count=506),
            limit_at("count", "bar-number", BAR_LIMIT, "Count reaches a point in a bar above 1010000."))

    # ---- version and operation pinning
    def pin(op, version, **f):
        r = {"version": version, "operation": op}
        r.update(TA.json())
        r.update(f)
        return r

    window = {"firstFrame": "0", "endFrameExclusive": "4800"}
    add_raw("operation-window-in-0-3-request",
            "A 0.3 request naming window, with window's fields: the 0.3 operation error, five names (step 3b).",
            pin("window", "0.3", window=window, divisions=[5, 6]),
            invalid("operation", "allowed-value", OPS_03, "0.3"))
    add_raw("operation-phase-in-0-2-request",
            "A 0.2 request naming phase, with its fields: the 0.2 operation error, three names.",
            pin("phase", "0.2", cycleLength=dur(1, "bars"), points=[inst_json(FR(0))]),
            invalid("operation", "allowed-value", OPS_02, "0.2"))
    add_raw("operation-count-in-0-1-request",
            "A 0.1 request naming count: operation is an unknown field in 0.1.",
            pin("count", "0.1", window=window),
            invalid("operation", "unknown-field", M_UNKNOWN_V1, "0.1"))
    add_raw("operation-not-in-0-4", "A 0.4 request naming an operation 0.4 does not define.",
            pin("ramp", "0.4", times=[]), invalid("operation", "allowed-value", OPS_04))
    add_raw("grid-0-4-error-carries-0-4", "A 0.4 grid request with start bar 0: the error carries the identified version.",
            request(None, TA, startBar=0, barCount=1, divisions=[5, 6]),
            invalid("startBar", "positive-whole-number", "Start bar must be a whole number of 1 or more."))


# ============================================================================= the two changed files
SUPPORTED = ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]


def changed_version_files():
    out = []
    for name, version, desc in [
        ("version-99-0", "99.0", 'The version "99.0" is well formed but not supported.'),
        ("unsupported-version-0-9", "0.9",
         "A well-formed version no build supports: the error lists every supported version, now including 0.8."),
    ]:
        req = request(None, TA, version=version, startBar=1, barCount=1, divisions=[5, 6])
        exp = error("0.1", "unsupported-version", requested=version,
                    message=f"Contract version {version} is not supported. Supported versions: "
                            + ", ".join(SUPPORTED) + ".", supported=SUPPORTED)
        out.append({"folder": "raw", "name": name, "description": desc, "request": req, "expected": exp})
    return out


# ============================================================================= assembly
def build_all():
    """Build every fixture into FIXTURES (idempotent) and return it."""
    if not FIXTURES:
        build_window_and_count()
        build_phase_and_unphase()
        build_coincidence()
        build_raw()
    return FIXTURES


def render(f):
    return raw_text(f) if f["folder"] == "raw" else result_text(f)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main():
    build_all()
    everything = FIXTURES + changed_version_files()
    written = {}
    for f in everything:
        path = f"fixtures/{f['folder']}/{f['name']}.json"
        target = ROOT / path
        target.parent.mkdir(parents=True, exist_ok=True)
        data = render(f).encode("utf-8")
        target.write_bytes(data)
        written[path] = sha256(data)
    lines = {}
    for script in ("model.py", "check_model.py", "generate_fixtures.py"):
        lines[f"{DERIVATION}/{script}"] = sha256((HERE / script).read_bytes())
    lines.update(written)
    manifest = "".join(f"{h}  {p}\n" for p, h in sorted(lines.items()))
    (HERE / "MANIFEST.sha256").write_text(manifest, encoding="utf-8")
    counts = {}
    for f in FIXTURES:
        counts[f["folder"]] = counts.get(f["folder"], 0) + 1
    print("new fixtures:", dict(sorted(counts.items())), "total", len(FIXTURES))
    print("changed fixtures:", [f["name"] for f in changed_version_files()])
    print("manifest entries:", len(lines))


if __name__ == "__main__":
    main()
