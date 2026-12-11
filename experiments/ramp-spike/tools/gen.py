"""Generator of the ramp spike: lattice, tempo strings, the four ramp cases, the control maps
and the representative requests for contract 0.8.

Standard library only. It shares no code with the engine. Request *inputs* are chosen with
the help of an exact geometry object (`geo`, an `oracle.Map`) passed in by the caller, so
that a request lands in the bar it is meant to scan; the *expected outputs* come from the
oracle alone.

A map is a plain dict:
    {"case": str, "sample_rate": int, "q": int | None, "bars": int, "segments": [segment...],
     "input_limit_failures": [(step index, rule)...]}
and a segment is
    {"bar": int, "tempo": Fraction, "tempo_text": str, "meter": (num, den), "grouping": [int...]}
"""

import json
import math
import random
import re
from fractions import Fraction as F

VERSION = "0.8"
N_STEPS = 64
EXTRA_BARS = 8
SAMPLE_RATES = (44100, 48000, 96000)
PRIMARY_Q = 8
OTHER_QS = (1, 2, 4, 16, 32, 64)

# (start, end) quarter-note BPM of the four cases, ascending and descending.
CASES = {"R1": (90, 150), "R2": (150, 90), "R3": (60, 180), "R4": (180, 60)}

# Meters cycle by step.
METERS = [
    ((4, 4), [1, 1, 1, 1]),
    ((7, 8), [2, 2, 3]),
    ((3, 4), [1, 1, 1]),
    ((5, 8), [3, 2]),
    ((6, 8), [3, 3]),
    ((12, 8), [3, 3, 3, 3]),
]

OPERATIONS = [
    "grid",
    "resolve",
    "locate",
    "offset",
    "window",
    "count",
    "phase",
    "unphase",
    "coincidence",
    "pulses",
    "pulse-count",
    "reexpress",
]
REEXPRESS_RATES = [22050, 44100, 96000]


# ---------------------------------------------------------------- lattice and tempo strings


def ramp_targets(start, end, n):
    """The linear targets T_i = start + (end - start) * i / (n - 1), exact."""
    start, end = F(start), F(end)
    return [start + (end - start) * i / (n - 1) for i in range(n)]


def lattice_a(sample_rate, q, tempo):
    """a = round(240 * sr * q / tempo), a half going up. The whole note is a/q frames."""
    x = F(240 * sample_rate * q) / F(tempo)
    return math.floor(x + F(1, 2))


def lattice_tempo(sample_rate, q, a):
    """The tempo (quarter-note BPM) whose whole note is exactly a/q frames."""
    return F(240 * sample_rate * q, a)


def tempo_string(tempo):
    """Reduce first; an integer below 10^6 is sent as an integer, otherwise as n/d."""
    t = F(tempo)  # Fraction is always reduced
    if t.denominator == 1 and t.numerator < 10**6:
        return str(t.numerator)
    return "%d/%d" % (t.numerator, t.denominator)


def tempo_limit_failure(text):
    """The written-limit rule a tempo string fails (judged on the string as sent), else None."""
    if re.fullmatch(r"[0-9]+/[0-9]+", text):
        num, den = text.split("/")
        if len(num) > 12:
            return "tempo-numerator-digits"
        if len(den) > 7:
            return "tempo-denominator-digits"
        return None
    if re.fullmatch(r"[0-9]+(\.[0-9]+)?", text):
        whole, _, decimals = text.partition(".")
        if len(whole) > 6:
            return "tempo-whole-digits"
        if len(decimals) > 6:
            return "tempo-decimal-digits"
        return None
    return "tempo-text"


# ---------------------------------------------------------------- maps


def _segment(bar, tempo, step):
    meter, grouping = METERS[step % len(METERS)]
    return {
        "bar": bar,
        "tempo": F(tempo),
        "tempo_text": tempo_string(tempo),
        "meter": meter,
        "grouping": list(grouping),
    }


def _finish(m):
    m["input_limit_failures"] = [
        (i, rule)
        for i, s in enumerate(m["segments"])
        if (rule := tempo_limit_failure(s["tempo_text"])) is not None
    ]
    return m


def ramp_map(case, sample_rate, q, n=N_STEPS, extra=EXTRA_BARS):
    """One ramp: n exact bar-aligned steps on the lattice, then `extra` bars at the last tempo."""
    start, end = CASES[case]
    segments = []
    for i, target in enumerate(ramp_targets(start, end, n)):
        a = lattice_a(sample_rate, q, target)
        seg = _segment(i + 1, lattice_tempo(sample_rate, q, a), i)
        seg["a"] = a
        seg["target"] = target
        segments.append(seg)
    return _finish(
        {"case": case, "sample_rate": sample_rate, "q": q, "bars": n + extra, "segments": segments}
    )


def control_map(kind, bars=N_STEPS + EXTRA_BARS, sample_rate=48000):
    """Controls, one 4/4 bar per segment at 48 kHz: distinct integers 100, 101, ...; distinct
    one-decimal tempos 100.0, 100.1, ...; or two alternating tempos (repeated values)."""
    if kind == "integers":
        tempos = [F(100 + i) for i in range(bars)]
    elif kind == "decimals":
        tempos = [F(1000 + i, 10) for i in range(bars)]
    elif kind == "repeated":
        tempos = [F(100 + (i % 2)) for i in range(bars)]
    else:
        raise ValueError(kind)
    segments = [
        {
            "bar": i + 1,
            "tempo": t,
            "tempo_text": tempo_string(t),
            "meter": (4, 4),
            "grouping": [1, 1, 1, 1],
        }
        for i, t in enumerate(tempos)
    ]
    return _finish(
        {"case": "control-" + kind, "sample_rate": sample_rate, "q": None, "bars": bars, "segments": segments}
    )


def _tempo_json(text):
    return {"value": text, "note": "quarter"}


def _def_json(seg):
    return {
        "tempo": _tempo_json(seg["tempo_text"]),
        "meter": {"numerator": seg["meter"][0], "denominator": seg["meter"][1]},
        "beatGrouping": list(seg["grouping"]),
    }


def timeline_json(m):
    """The wire members of the map: the top level (segment 1) and `changes` for the rest."""
    first = m["segments"][0]
    body = _def_json(first)
    body["sampleRate"] = m["sample_rate"]
    if len(m["segments"]) > 1:
        body["changes"] = [{"at": {"bar": s["bar"]}, **_def_json(s)} for s in m["segments"][1:]]
    return body


# ---------------------------------------------------------------- requests


def frac(value):
    value = F(value)
    return {"numerator": str(value.numerator), "denominator": str(value.denominator)}


def coord(bar, span, fraction):
    return {"bar": bar, "span": span, "fraction": frac(fraction)}


def dumps(request):
    return json.dumps(request, separators=(",", ":"))


def _base(op, m):
    req = {"version": VERSION, "operation": op}
    req.update(timeline_json(m))
    return req


DIVISIONS = [2, 3]

# The unit used by the unit-bearing operations at each bar (phase, unphase, offset, pulses).
UNITS = ["bars", "whole-notes", "frames", "seconds", "spans"]
CYCLE = {"bars": F(3, 2), "whole-notes": F(5, 8), "frames": F(40000), "seconds": F(3, 4), "spans": F(5, 2)}
PULSE = {"bars": F(1, 2), "whole-notes": F(3, 8), "frames": F(5000), "seconds": F(1, 8), "spans": F(1, 2)}


def _rng(m, op, bar, tag=""):
    return random.Random("%s|%d|%s|%s|%d|%s" % (m["case"], m["sample_rate"], m["q"], op, bar, tag))


def _position(geo, m, bar, unit, r):
    """A small exact position inside `bar`, expressed in `unit`: (time t, measure x).

    The measure is chosen so that no request component is large (a frame is an integer
    frame, bars/spans/whole-notes are small fractions), so a refusal can only come from an
    output, never from the request as written."""
    start, end = geo.bar_start(bar), geo.bar_start(bar + 1)
    if unit in ("frames", "seconds"):
        frame = F(math.floor(start + (end - start) * r))
        return frame, (frame if unit == "frames" else frame / m["sample_rate"])
    if unit == "bars":
        return start + (end - start) * r, F(bar - 1) + r
    if unit == "spans":
        return None, geo.span_count(bar) + r * geo.n_spans(bar)
    # whole-notes: the measure at the start of the bar is a sum of small fractions
    mu0 = geo.measure("whole-notes", start)
    mu1 = geo.measure("whole-notes", end)
    return None, mu0 + (mu1 - mu0) * r


def request_for(op, m, bar, geo, assign_rotation=True):
    """The scan request of `op` for bar `bar` (1 to m['bars']), deterministic."""
    rng = _rng(m, op, bar)
    r = F(rng.choice([1, 2, 3, 4, 5]), rng.choice([7, 9, 11]))  # in (0, 1)
    nsp = geo.n_spans(bar)
    span = 1 + (bar + rng.randrange(nsp)) % nsp
    unit = UNITS[bar % len(UNITS)]
    start, end = geo.bar_start(bar), geo.bar_start(bar + 1)
    window = {"firstFrame": str(math.floor(start)), "endFrameExclusive": str(math.floor(end))}
    assign = "nearest-frame" if (bar % 2 == 0 and assign_rotation) else "time"
    req = _base("resolve" if op == "resolve-start" else op, m)

    if op == "resolve-start":
        req["points"] = [coord(bar, 1, 0)]
    elif op == "grid":
        req.update({"startBar": bar, "barCount": 1, "divisions": list(DIVISIONS)})
    elif op == "resolve":
        req.update({"points": [coord(bar, span, r)], "divisions": list(DIVISIONS)})
    elif op == "locate":
        t = start + (end - start) * r
        if bar % 2:
            req["times"] = [{"frame": str(math.floor(t)), "remainder": frac(t - math.floor(t))}]
        else:
            req["times"] = [{"seconds": frac(t / m["sample_rate"])}]
    elif op == "offset":
        _, x = _position(geo, m, bar, unit, F(1, 3))
        req["items"] = [{"from": coord(1, 1, 0), "by": {"amount": frac(x), "unit": unit}}]
    elif op in ("window", "count"):
        req.update({"window": window, "divisions": list(DIVISIONS), "assign": assign})
    elif op == "phase":
        t, x = _position(geo, m, bar, unit, F(1, 3))
        instants = [{"coordinate": coord(bar, span, r)}]
        instants.append({"frame": str(math.floor(start))})
        req.update({"cycleLength": {"amount": frac(CYCLE[unit]), "unit": unit}, "points": instants})
    elif op == "unphase":
        _, x = _position(geo, m, bar, unit, F(1, 3))
        length = CYCLE[unit]
        k = math.floor(x / length)
        req.update(
            {
                "cycleLength": {"amount": frac(length), "unit": unit},
                "items": [{"cycle": str(k), "phase": frac(x / length - k)}],
            }
        )
    elif op == "coincidence":
        cls = bar % 4
        if cls == 0:
            unit_c, lens, per = "bars", [F(1, 2), F(1, 3)], F(1)
        elif cls == 1:
            unit_c, lens, per = "whole-notes", [F(3, 8), F(1, 4)], F(3, 4)
        elif cls == 2:
            unit_c, lens, per = "frames", [F(24000), F(16000)], F(48000)
        else:
            unit_c, lens, per = "spans", [F(3, 2), F(2)], F(6)
        mid = start + (end - start) / 2
        mu = geo.measure(unit_c, mid)
        count = max(1, min(1000, math.floor(mu / per) + 1))
        req.update(
            {
                "cycleLengths": [{"amount": frac(x), "unit": unit_c} for x in lens],
                "count": count,
                "divisions": list(DIVISIONS),
            }
        )
    elif op in ("pulses", "pulse-count"):
        req.update(
            {
                "cycleLength": {"amount": frac(PULSE[unit]), "unit": unit},
                "window": window,
                "assign": assign,
            }
        )
        if bar % 3 == 0:
            req["anchor"] = {"coordinate": coord(2, 2, F(1, 3))}
        elif bar % 3 == 1:
            req["anchor"] = {"frame": "0"}
    elif op == "reexpress":
        req.update(
            {
                "points": [{"coordinate": coord(bar, span, r)}, {"frame": str(math.floor(start))}],
                "sampleRates": list(REEXPRESS_RATES),
            }
        )
    else:
        raise ValueError(op)
    return req


def batched_resolve(m):
    """One resolve of the start of every bar, for the cross-check against the per-bar scan."""
    req = _base("resolve", m)
    req["points"] = [coord(b, 1, 0) for b in range(1, m["bars"] + 1)]
    return req


def whole_map_requests(m, geo):
    """Whole-map requests: grid over every bar, window, count, pulses and pulse-count over the
    whole range (these touch every bar at once)."""
    end = geo.bar_start(m["bars"] + 1)
    window = {"firstFrame": "0", "endFrameExclusive": str(math.floor(end))}
    out = []
    g = _base("grid", m)
    g.update({"startBar": 1, "barCount": m["bars"], "divisions": list(DIVISIONS)})
    out.append(("grid-all", g))
    for op in ("window", "count"):
        r = _base(op, m)
        r.update({"window": window, "divisions": list(DIVISIONS), "assign": "time"})
        out.append((op + "-all", r))
    for op in ("pulses", "pulse-count"):
        r = _base(op, m)
        r.update({"cycleLength": {"amount": frac(F(3, 8)), "unit": "whole-notes"}, "window": window, "assign": "time"})
        out.append((op + "-all", r))
    return out
