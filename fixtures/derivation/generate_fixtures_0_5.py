"""Derive the TimeTravel 0.5 fixtures (exact rational tempo) from the independent exact model.

    python3 fixtures/derivation/generate_fixtures_0_5.py

Writes (relative to the repository root, and nowhere else) the files of `fixtures/contract-0.5/`
(`grid/`, `ops/` and `raw/`) and `fixtures/derivation/MANIFEST-0.5.sha256` (SHA-256 of the scripts and
of every file written). It never touches `fixtures/derivation/MANIFEST.sha256` or any fixture of an
earlier contract.

Every request value and every expected document is computed by `model.py` and `model_0_5.py` (exact
`Fraction` arithmetic), never typed by hand and never taken from the engine. The only literals are the
prose of the descriptions and the error messages of the contract (contract-summary section 4).
Standard library only; not run by scripts/check.sh.
"""
import hashlib
import sys
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import generate_fixtures as G  # noqa: E402  (request, error, invalid, limit_at, raw_text, result_text)
from model import (C, D127, FR, ORIGIN, SEC, coord_doc, count_doc, dur, fl, fr, inst_json,  # noqa: E402
                   pdoc_cycle, phase_doc, unphase_doc, unit_frames, window_doc, coincidence_doc, ce)
from model_0_5 import (TL5, components, fits, grid_doc, locate_doc, next_prime, offset_doc,  # noqa: E402
                       prev_prime, reexpress_doc, resolve_doc)

ROOT = HERE.parents[1]
OUT = "fixtures/contract-0.5"
VERSION = "0.5"

# ----------------------------------------------------------------------------- timelines
V1 = TL5("400/3", "quarter", 4, 4, [1, 1, 1, 1], 48000)            # a quarter note is 21,600 frames
V2 = TL5("7/2", "eighth", 7, 8, [2, 2, 3], 48000, dotted=True)     # 7/2 dotted eighth notes a minute
V3 = TL5("3/7", "quarter", 3, 4, [1, 1, 1], 44100)                 # 3/7 quarter notes a minute
EXTREME = TL5("999999999989/1000003", "quarter", 4, 4, [1, 1, 1, 1], 48000)   # for the bound pairs

MESSAGES = {
    "tempo-text": "Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3.",
    "ratio-text": "A ratio tempo must be written as two whole numbers separated by one slash, such as 400/3: digits only, with no sign, space or decimal point.",
    "numerator": "Tempo ratio has more than 12 digits before the slash.",
    "denominator": "Tempo ratio has more than 7 digits after the slash.",
    "zero-denominator": "Tempo ratio denominator must be greater than zero.",
    "zero": "Tempo must be greater than zero.",
    "whole": "Tempo has more than 6 digits before the decimal point.",
    "decimals": "Tempo has more than 6 digits after the decimal point.",
}
SUPPORTED = ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]

FIXTURES = []
_names = set()


def add(folder, name, description, request, expected):
    assert (folder, name) not in _names, name
    _names.add((folder, name))
    assert description.isascii() and name.isascii(), name
    FIXTURES.append({"folder": folder, "name": name, "description": description,
                     "request": request, "expected": expected})


def at_0_5(doc):
    doc["version"] = VERSION
    return doc


def request(op, tl, **fields):
    return G.request(op, tl, VERSION, **fields)


def unrepresentable(field, version=VERSION):
    return G.error(version, "unrepresentable-value", field=field, rule="exact-value-bound",
                   limit=("exact-integer-magnitude", str(D127)), message=G.M_UNREPRESENTABLE)


# ============================================================================= grid
def build_grid():
    base = dict(startBar=1, barCount=1, divisions=[7])
    doc = grid_doc(V1, 1, 1, [7])
    add("grid", "grid-400-3-one-bar-division-7",
        "400/3 quarter notes a minute, 4/4, 48 kHz: a quarter note is exactly 21,600 frames and the bar ends (bar 2 starts) at frame 86,400 with remainder 0; one seventh of the first quarter note is frame 3,085 and 5/7 (9/140 s).",
        request(None, V1, **base), doc)
    # The spelling twins carry no divisions: the bar (with its exact boundaries) shows the tempo.
    twin = dict(startBar=1, barCount=1, divisions=[])
    twin_doc = grid_doc(V1, 1, 1, [])
    add("grid", "grid-400-3-one-bar-no-divisions",
        "400/3, one bar, no divisions: the bar and its four spans end exactly at frames 21,600, 43,200, 64,800 and 86,400 (the reference for the spellings below).",
        request(None, V1, **twin), twin_doc)
    add("grid", "grid-800-6-is-400-3",
        "The tempo 800/6 is read as 400/3: the same answer as grid-400-3-one-bar-no-divisions.",
        request(None, TL5("800/6", "quarter", 4, 4, [1, 1, 1, 1], 48000), **twin), twin_doc)
    add("grid", "grid-0400-3-is-400-3",
        "Leading zeros are counted as written (4 digits, within 12) and do not change the tempo: 0400/3 is 400/3.",
        request(None, TL5("0400/3", "quarter", 4, 4, [1, 1, 1, 1], 48000), **twin), twin_doc)
    ta = TL5("120/1", "quarter", 4, 4, [1, 1, 1, 1], 48000)
    add("grid", "grid-120-1-is-120",
        "120/1 is the whole-number tempo 120: bar 1 at 48 kHz, no divisions (the bar ends at frame 96,000).",
        request(None, ta, startBar=1, barCount=1, divisions=[]), grid_doc(ta, 1, 1, []))
    dotted = TL5("5/3", "thirty-second", 4, 4, [1, 1, 1, 1], 48000, dotted=True)
    add("grid", "grid-dotted-thirty-second-5-3",
        "A dotted thirty-second note counted at 5/3 a minute (a counted note lasts 36 s): bar 1, no divisions.",
        request(None, dotted, startBar=1, barCount=1, divisions=[]), grid_doc(dotted, 1, 1, []))
    decimal = TL5("133.333333", "quarter", 4, 4, [1, 1, 1, 1], 48000)
    add("grid", "grid-133-333333-is-not-400-3",
        "The nearest decimal to 400/3, 133.333333: a quarter note is 21,600.000054 frames, so the bar ends at frame 86,400 with a remainder. The exact ratio has none.",
        request(None, decimal, **twin), grid_doc(decimal, 1, 1, []))
    for name, tl, divs, desc in [
        ("grid-1-1000000-is-0-000001", TL5("1/1000000", "quarter", 4, 4, [1, 1, 1, 1], 48000), [],
         "1/1000000 is the smallest decimal tempo 0.000001 written as a ratio."),
        ("grid-999999999999-1000000-is-999999-999999",
         TL5("999999999999/1000000", "quarter", 4, 4, [1, 1, 1, 1], 48000), [3],
         "999999999999/1000000 is the largest decimal tempo 999999.999999 written as a ratio; division 3 is unavailable (a step under one frame)."),
        ("grid-ratio-slowest-1-9999999", TL5("1/9999999", "quarter", 4, 4, [1, 1, 1, 1], 48000), [],
         "The slowest legal ratio, 1/9999999: a bar is about 1.15 * 10^14 frames."),
        ("grid-ratio-fastest-999999999999-1", TL5("999999999999/1", "quarter", 4, 4, [1, 1, 1, 1], 48000), [2],
         "The fastest legal ratio, 999999999999/1: a counted note is a few thousandths of a frame, so division 2 is unavailable in every span."),
    ]:
        add("grid", name, desc, request(None, tl, startBar=1, barCount=1, divisions=divs), grid_doc(tl, 1, 1, divs))
    # LD-1 and LD-2 (delivery plan section 5): a large denominator emitted, and the unavailable extreme.
    ld = TL5("999999999989/1000000", "thirty-second", 31, 32, [31], 1_000_000, dotted=True)
    add("grid", "grid-large-denominator-division-13",
        "LD-1: tempo 999999999989/1000000, dotted thirty-second, 31/32, one span of 31, 1,000,000 Hz, bar 1, division 13: the span is about 1,240.00000001 frames, so 13 ticks are emitted; the largest reduced denominator is 12,999,999,999,857.",
        request(None, ld, startBar=1, barCount=1, divisions=[13]), grid_doc(ld, 1, 1, [13]))
    add("grid", "grid-large-denominator-division-999983-is-unavailable",
        "LD-2: the same timeline, division 999,983: the step is under one frame, so no tick is emitted and the unavailable span reports framesPerStep 1240000000000000/999982999989000187.",
        request(None, ld, startBar=1, barCount=1, divisions=[999983]), grid_doc(ld, 1, 1, [999983]))


# ============================================================================= the other operations
def win(tl, a, b, divs, assign=None):
    fields = {"window": {"firstFrame": str(a), "endFrameExclusive": str(b)}, "divisions": list(divs)}
    if assign:
        fields["assign"] = assign
    return fields


def build_window_and_count():
    bar1, bar2 = ce(V1.B), ce(V2.B)
    for op, doc_of in (("window", window_doc), ("count", count_doc)):
        specs = [
            (V1, 0, bar1, [3], None, "400/3, 4/4: the whole of bar 1 (frames 0 to 86,399), division 3, assign time."),
            (V2, bar2 - 500, bar2 + 500, [3], "nearest-frame",
             "7/2 dotted eighth notes a minute, 7/8 grouped 2+2+3: 1,000 frames across the bar line, division 3, assign nearest-frame."),
            (V3, 0, ce(V3.L[0]), [2, 3] if op == "window" else [7], None,
             "3/7 quarter notes a minute, 3/4, 44.1 kHz: the first beat span, assign time."),
        ]
        for n, (tl, a, b, divs, assign, desc) in enumerate(specs, 1):
            doc = at_0_5(doc_of(tl, divs, a, b, assign or "time"))
            add("ops", f"{op}-ratio-{n}", f"{op.capitalize()}: {desc}", request(op, tl, **win(tl, a, b, divs, assign)), doc)


def cyc_fields(amount, unit, anchor=None):
    out = {"cycleLength": dur(amount, unit)}
    if anchor is not None:
        out["anchor"] = inst_json(anchor)
    return out


def build_phase_unphase_coincidence():
    # phase
    for n, (tl, amount, unit, anchor, pts, desc) in enumerate([
        (V1, F(3), "spans", None, [C(1, 1), C(1, 4), C(2, 2, F(1, 2))],
         "400/3, a cycle of 3 beat spans from the origin: instants (1,1,0), (1,4,0) and (2,2,1/2)."),
        (V2, F(1), "whole-notes", C(1, 2), [C(2, 1), C(2, 3, F(1, 2)), SEC(5)],
         "7/2 dotted eighth notes a minute, a cycle of one whole note from (1,2,0): two coordinates and an instant in seconds."),
        (V3, F(1, 2), "bars", None, [C(1, 1, F(1, 3)), FR(1000, F(1, 2))],
         "3/7 quarter notes a minute, a cycle of half a bar: a coordinate and a frame with a remainder."),
    ], 1):
        doc = at_0_5(phase_doc(tl, amount, unit, anchor or ORIGIN, pts))
        add("ops", f"phase-ratio-{n}", "Phase: " + desc,
            request("phase", tl, **cyc_fields(amount, unit, anchor), points=[inst_json(p) for p in pts]), doc)
    # unphase
    for n, (tl, amount, unit, anchor, items, desc) in enumerate([
        (V1, F(1), "bars", C(2, 1), [(-1, F(1, 2)), (0, F(1, 3)), (2, F(0))],
         "400/3, a cycle of 1 bar anchored at (2,1,0): cycle -1 phase 1/2 is bar 1 span 3."),
        (V2, F(1, 2), "whole-notes", None, [(0, F(1, 7)), (3, F(2, 5))],
         "7/2 dotted eighth notes a minute, a cycle of half a whole note from the origin."),
        (V3, F(2), "bars", C(3, 2, F(1, 3)), [(-1, F(1, 4)), (1, F(3, 4))],
         "3/7 quarter notes a minute, a cycle of 2 bars anchored at (3,2,1/3)."),
    ], 1):
        doc = at_0_5(unphase_doc(tl, amount, unit, anchor or ORIGIN, items))
        add("ops", f"unphase-ratio-{n}", "Unphase: " + desc,
            request("unphase", tl, **cyc_fields(amount, unit, anchor),
                    items=[{"cycle": str(c), "phase": fr(p)} for c, p in items]), doc)
    # coincidence
    for n, (tl, cycles, anchor, count, desc) in enumerate([
        (V1, [(F(1, 3), "bars"), (F(1, 4), "bars")], None, 3,
         "400/3, cycles of 1/3 bar and 1/4 bar: they meet every bar; the first three meeting points."),
        (V2, [(F(2), "whole-notes"), (F(3), "whole-notes")], None, 3,
         "7/2 dotted eighth notes a minute, cycles of 2 and 3 whole notes (count omitted, the default 3)."),
        (V3, [(F(1), "spans"), (F(3, 2), "seconds")], C(1, 2), 2,
         "3/7 quarter notes a minute, equal spans: a cycle of one span and one of 3/2 second from (1,2,0), count 2."),
    ], 1):
        doc = at_0_5(coincidence_doc(tl, cycles, anchor or ORIGIN, count))
        fields = {"cycleLengths": [dur(a, u) for a, u in cycles]}
        if count != 3:
            fields["count"] = count
        if anchor is not None:
            fields["anchor"] = inst_json(anchor)
        add("ops", f"coincidence-ratio-{n}", "Coincidence: " + desc, request("coincidence", tl, **fields), doc)


def build_resolve_reexpress_locate_offset():
    for n, (tl, pts, divs, nearest, desc) in enumerate([
        (V1, [(1, 1, F(1, 7)), (2, 3, F(2, 5)), (1_000_000, 4, F(3, 4))], [5, 7], True,
         "400/3: three coordinates (the last in bar 1,000,000), divisions 5 and 7, nearest frame."),
        (V2, [(1, 3, F(1, 2)), (2, 1, F(0))], [], False, "7/2 dotted eighth notes a minute: two coordinates, no divisions."),
        (V3, [(1, 1, F(2, 3)), (5, 2, F(1, 3))], [3], False, "3/7 quarter notes a minute: two coordinates, division 3."),
    ], 1):
        fields = {"points": [coord_doc(c) for c in pts], "divisions": divs}
        if nearest:
            fields["frameRounding"] = "nearest"
        add("ops", f"resolve-ratio-{n}", "Resolve: " + desc, request("resolve", tl, **fields),
            resolve_doc(tl, pts, divs, nearest))
    for n, (tl, pts, rates, desc) in enumerate([
        (V1, [C(1, 1, F(1, 7)), FR(3085, F(5, 7))], [44100, 96000, 22050], "400/3: a coordinate and a frame with a remainder at three rates."),
        (V2, [C(2, 2, F(1, 3))], [48000], "7/2 dotted eighth notes a minute: one coordinate at its own rate."),
        (V3, [FR(1), C(1, 2, F(1, 2))], [8000, 192000], "3/7 quarter notes a minute: frame 1 and a coordinate at 8 and 192 kHz."),
    ], 1):
        add("ops", f"reexpress-ratio-{n}", "Reexpress: " + desc,
            request("reexpress", tl, points=[inst_json(p) for p in pts], sampleRates=rates),
            reexpress_doc(tl, pts, rates))
    for n, (tl, times, desc) in enumerate([
        (V1, [FR(86400), FR(3085, F(5, 7)), SEC(F(9, 140))], "400/3: frame 86,400 (bar 2), a frame with a remainder and 9/140 s."),
        (V2, [FR(0), SEC(F(1, 3))], "7/2 dotted eighth notes a minute: the origin and a third of a second."),
        (V3, [FR(123456), SEC(F(22, 7))], "3/7 quarter notes a minute: a frame and 22/7 seconds."),
    ], 1):
        add("ops", f"locate-ratio-{n}", "Locate: " + desc,
            request("locate", tl, times=[inst_json(t) for t in times]), locate_doc(tl, times))
    for n, (tl, items, desc) in enumerate([
        (V1, [((1, 1, F(0)), F(1, 3), "bars"), ((2, 2, F(1, 2)), F(7, 4), "whole-notes")],
         "400/3: a third of a bar from the origin, and 7/4 whole notes from (2,2,1/2)."),
        (V2, [((1, 2, F(1, 3)), F(5, 2), "seconds")], "7/2 dotted eighth notes a minute: 5/2 seconds from (1,2,1/3)."),
        (V3, [((1, 1, F(0)), F(1), "bars"), ((1, 3, F(1, 2)), F(100), "frames")],
         "3/7 quarter notes a minute: one bar from the origin, and 100 frames from (1,3,1/2)."),
    ], 1):
        add("ops", f"offset-ratio-{n}", "Offset: " + desc,
            request("offset", tl, items=[{"from": coord_doc(o), "by": dur(a, u)} for o, a, u in items]),
            offset_doc(tl, items))


# ============================================================================= the bound pairs
def pair(build):
    """The adjacent primes (success, refused) of the family `build(d)` -> (request fields, document).

    The largest component of the document grows with the prime `d`, so `g(x)` = "the document for the
    smallest prime above x fits" falls from true to false once. Bisection finds the last true x; then
    `ok` is the prime just above it and `bad` the next prime, and the model checks both."""
    def g(x):
        return fits(build(next_prime(x))[1])

    lo, hi = 2, D127            # g(lo) holds (a tiny prime); g(hi) does not (the written bound itself)
    assert g(lo) and not g(hi)
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if g(mid):
            lo = mid
        else:
            hi = mid
    ok = next_prime(lo)
    bad = next_prime(ok)
    assert fits(build(ok)[1]) and not fits(build(bad)[1]) and ok <= D127
    return ok, bad


def build_bound_pairs():
    tl = EXTREME
    one = ORIGIN[1]
    families = {
        "resolve": ("points[0]",
                    lambda d: ({"points": [coord_doc((1, 1, F(1, d)))]}, resolve_doc(tl, [(1, 1, F(1, d))])),
                    "the coordinate fraction 1/d, d prime: the point's remainder and seconds denominators grow with d"),
        "reexpress": ("points[0]",
                      lambda d: ({"points": [inst_json(C(1, 1, F(1, d)))], "sampleRates": [44100]},
                                 reexpress_doc(tl, [C(1, 1, F(1, d))], [44100])),
                      "the coordinate fraction 1/d, d prime, reexpressed at 44,100 Hz"),
        "locate": ("times[0]",
                   lambda d: ({"times": [inst_json(SEC(F(1, d)))]}, locate_doc(tl, [SEC(F(1, d))])),
                   "the time 1/d seconds, d prime: the coordinate's fraction denominator grows with d"),
        "offset": ("items[0]",
                   lambda d: ({"items": [{"from": coord_doc((1, 1, F(0))), "by": dur(F(1, d), "frames")}]},
                              offset_doc(tl, [((1, 1, F(0)), F(1, d), "frames")])),
                   "an offset of 1/d frames from the origin, d prime: the target's seconds denominator grows with d"),
        "phase": ("points[0]",
                  lambda d: (cyc_fields(F(1, d), "whole-notes") | {"points": [inst_json(C(2, 1))]},
                             phase_doc(tl, F(1, d), "whole-notes", ORIGIN, [C(2, 1)])),
                  "a cycle of 1/d whole notes, d prime: the cycle index of the start of bar 2 grows with d"),
        "unphase": ("items[0]",
                    lambda d: (cyc_fields(F(1), "whole-notes") | {"items": [{"cycle": "0", "phase": fr(F(1, d))}]},
                               unphase_doc(tl, F(1), "whole-notes", ORIGIN, [(0, F(1, d))])),
                    "the item phase 1/d of a one whole-note cycle, d prime: the position's denominators grow with d"),
    }
    for op, (field, build, what) in families.items():
        ok, bad = pair(build)
        if op == "phase":
            # The cycle summary is checked before the points (contract 0.4 order): when it no longer
            # fits, the refusal names `cycleLength`, and the point is never reached.
            assert fits(pdoc_cycle(tl, F(1, ok), "whole-notes"))
            if not fits(pdoc_cycle(tl, F(1, bad), "whole-notes")):
                field = "cycleLength"
                what += " (the cycle summary is the first value to leave the bound, so the refusal names cycleLength)"
        for tag, d in (("largest-success", ok), ("smallest-refused", bad)):
            fields, doc = build(d)
            expected = at_0_5(doc) if tag == "largest-success" else unrepresentable(field)
            add("ops", f"bound-{op}-{tag}",
                f"Bound pair for {op} at tempo 999999999989/1000003 (a ratio no decimal can write): {what}. "
                f"d = {d}, the {'largest' if tag == 'largest-success' else 'smallest'} prime that "
                f"{'still fits' if tag == 'largest-success' else 'is refused'} (its neighbour is {bad if tag == 'largest-success' else ok}).",
                request(op, tl, **fields), expected)
    # coincidence: two cycles of whole notes whose period is the product of their primes
    d1 = 1_000_000_007

    def build(d):
        cycles = [(F(d1), "whole-notes"), (F(d), "whole-notes")]
        return ({"cycleLengths": [dur(a, u) for a, u in cycles], "count": 0},
                coincidence_doc(tl, cycles, ORIGIN, 0))

    ok, bad = pair(build)
    for tag, d in (("largest-success", ok), ("smallest-refused", bad)):
        fields, doc = build(d)
        expected = at_0_5(doc) if tag == "largest-success" else unrepresentable("cycleLengths")
        add("ops", f"bound-coincidence-{tag}",
            f"Bound pair for coincidence at tempo 999999999989/1000003: cycles of {d1} and d whole notes, d prime, "
            f"count 0 (the period alone). d = {d}, the {'largest' if tag == 'largest-success' else 'smallest'} prime that "
            f"{'still fits' if tag == 'largest-success' else 'is refused'}.",
            request("coincidence", tl, **fields), expected)


# ============================================================================= raw cases
def grid_text(version, tempo_value, **over):
    req = request(None, V1, startBar=1, barCount=2, divisions=[7])
    req["version"] = version
    req["tempo"] = {"value": tempo_value, "note": "quarter"}
    req.update(over)
    return req


def rule_error(version, rule, message):
    return G.invalid("tempo.value", rule, message, version=version)


def build_raw():
    shapes = [("-400/3", "sign-minus"), ("+400/3", "sign-plus"), ("400/-3", "denominator-sign"),
              ("1.5/3", "decimal-point-numerator"), ("400/1.5", "decimal-point-denominator"),
              ("400/3/2", "two-slashes"), ("/3", "numerator-missing"), ("400/", "denominator-missing"),
              ("4 00/3", "space-inside"), (" 400/3", "space-before"), ("400/3 ", "space-after"),
              ("1e3/3", "exponent")]
    for text, slug in shapes:
        add("raw", f"tempo-ratio-shape-{slug}", f'The tempo text "{text}" is not two digit strings separated by one slash.',
            grid_text(VERSION, text), rule_error(VERSION, "tempo-ratio-text", MESSAGES["ratio-text"]))
    limit = lambda name, value, msg: G.limit_at("tempo.value", name, value, msg, version=VERSION)  # noqa: E731
    for text, slug, desc in [
        ("1234567890123/7", "numerator-13-digits", "13 digits before the slash."),
        ("0000000000001/7", "numerator-leading-zeros-13-digits", "13 digits before the slash, twelve of them zeros: digits count as written."),
        ("1234567890123/0", "numerator-limit-before-zero-denominator", "13 digits before the slash and a zero denominator: the numerator limit is judged first."),
        ("1234567890123/12345678", "both-limits-numerator-first", "Both limits exceeded: the numerator is judged first."),
    ]:
        add("raw", f"tempo-ratio-{slug}", f'Tempo "{text}": {desc}', grid_text(VERSION, text),
            limit("tempo-numerator-digits", 12, MESSAGES["numerator"]))
    for text, slug, desc in [
        ("400/12345678", "denominator-8-digits", "8 digits after the slash."),
        ("400/00000001", "denominator-leading-zeros-8-digits", "8 digits after the slash, seven of them zeros."),
        ("0/12345678", "denominator-limit-before-zero-numerator", "8 digits after the slash and a zero numerator: the digit limit is judged first."),
    ]:
        add("raw", f"tempo-ratio-{slug}", f'Tempo "{text}": {desc}', grid_text(VERSION, text),
            limit("tempo-denominator-digits", 7, MESSAGES["denominator"]))
    for text, slug in [("400/0", "400-over-0"), ("0/0", "0-over-0"), ("400/0000000", "400-over-seven-zeros")]:
        add("raw", f"tempo-ratio-zero-denominator-{slug}", f'Tempo "{text}": the denominator reads as zero.',
            grid_text(VERSION, text), rule_error(VERSION, "tempo-ratio-denominator", MESSAGES["zero-denominator"]))
    for text, slug in [("0/3", "0-over-3"), ("0000/1", "zeros-over-1")]:
        add("raw", f"tempo-ratio-zero-numerator-{slug}", f'Tempo "{text}": the numerator reads as zero.',
            grid_text(VERSION, text), rule_error(VERSION, "greater-than-zero", MESSAGES["zero"]))
    for version in ("0.1", "0.2", "0.3", "0.4"):
        add("raw", f"tempo-ratio-at-{version.replace('.', '-')}",
            f"The ratio tempo 400/3 in a request that names {version}: the old tempo-text error, carrying {version}.",
            grid_text(version, "400/3"), rule_error(version, "tempo-text", MESSAGES["tempo-text"]))
    for text, slug, error in [
        ("0000000120", "decimal-whole-digits", G.limit_at("tempo.value", "tempo-whole-digits", 6, MESSAGES["whole"], version=VERSION)),
        ("0.0000000", "decimal-decimal-digits", G.limit_at("tempo.value", "tempo-decimal-digits", 6, MESSAGES["decimals"], version=VERSION)),
        ("abc", "decimal-text-abc", rule_error(VERSION, "tempo-text", MESSAGES["tempo-text"])),
        ("120.", "decimal-text-trailing-point", rule_error(VERSION, "tempo-text", MESSAGES["tempo-text"])),
        (".5", "decimal-text-leading-point", rule_error(VERSION, "tempo-text", MESSAGES["tempo-text"])),
        ("0", "decimal-zero", rule_error(VERSION, "greater-than-zero", MESSAGES["zero"])),
    ]:
        add("raw", f"tempo-{slug}-at-0-5", f'The decimal text "{text}" at 0.5: the 0.4 rule, limit and message, with the version 0.5.',
            grid_text(VERSION, text), error)
    bad_note = grid_text(VERSION, "400/")
    bad_note["tempo"]["note"] = "bogus"
    add("raw", "tempo-ratio-error-order-before-note",
        "A bad ratio and a bad counted note: the tempo is judged first.", bad_note,
        rule_error(VERSION, "tempo-ratio-text", MESSAGES["ratio-text"]))
    bad_meter = grid_text(VERSION, "400/0")
    bad_meter["meter"] = {"numerator": 99, "denominator": 4}
    add("raw", "tempo-ratio-error-order-before-meter",
        "A zero ratio denominator and a bad meter numerator: the tempo is judged first.", bad_meter,
        rule_error(VERSION, "tempo-ratio-denominator", MESSAGES["zero-denominator"]))
    add("raw", "tempo-ratio-at-0-6",
        "A ratio tempo in a request that names 0.9 (the probe named 0.6 until contract 0.6 made it a supported version, 0.7 from then until contract 0.7 made that one supported too, and 0.8 from then until contract 0.8 made that one supported as well, so it was retargeted to 0.9; the 0.6 build's answer to the original request is contract-0.6/grid/tempo-ratio-original-probe-at-0-6, the 0.7 build's answer to the 0.7 form is contract-0.7/grid/tempo-ratio-original-probe-at-0-7 and the 0.8 build's answer to the 0.8 form is contract-0.8/grid/tempo-ratio-original-probe-at-0-8): unsupported-version, found before any field.",
        grid_text("0.9", "400/3"),
        G.error("0.1", "unsupported-version", requested="0.9",
                message="Contract version 0.9 is not supported. Supported versions: " + ", ".join(SUPPORTED) + ".",
                supported=SUPPORTED))
    too_big = str(D127 + 1)
    for op in ("window", "count"):
        req = request(op, V1, window={"firstFrame": too_big, "endFrameExclusive": str(D127 + 2)}, divisions=[3])
        add("raw", f"{op}-frame-bound-above-the-limit-at-a-ratio-tempo",
            f"A {op} whose first frame is written as 2^127 at the ratio tempo 400/3: the written bound, unrepresentable-value at the component.",
            req, unrepresentable("window.firstFrame"))


# ============================================================================= assembly
def build_all():
    if not FIXTURES:
        build_grid()
        build_window_and_count()
        build_phase_unphase_coincidence()
        build_resolve_reexpress_locate_offset()
        build_bound_pairs()
        build_raw()
    return FIXTURES


def render(f):
    return G.raw_text(f) if f["folder"] == "raw" else G.result_text(f)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main():
    build_all()
    written = {}
    for f in FIXTURES:
        path = f"{OUT}/{f['folder']}/{f['name']}.json"
        target = ROOT / path
        target.parent.mkdir(parents=True, exist_ok=True)
        data = render(f).encode("utf-8")
        target.write_bytes(data)
        written[path] = sha256(data)
    lines = {f"fixtures/derivation/{s}": sha256((HERE / s).read_bytes())
             for s in ("model.py", "model_0_5.py", "generate_fixtures.py", "generate_fixtures_0_5.py")}
    lines.update(written)
    (HERE / "MANIFEST-0.5.sha256").write_text("".join(f"{h}  {p}\n" for p, h in sorted(lines.items())),
                                              encoding="utf-8")
    counts = {}
    for f in FIXTURES:
        counts[f["folder"]] = counts.get(f["folder"], 0) + 1
    print("fixtures:", dict(sorted(counts.items())), "total", len(FIXTURES))
    print("bytes:", sum(len(render(f).encode()) for f in FIXTURES))


if __name__ == "__main__":
    main()
