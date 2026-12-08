"""Independent exact-fraction model of the TimeTravel 0.5 contract (exact rational tempo).

Contract 0.5 adds one thing: a tempo written as a ratio, `p/q` (`400/3`), is read exactly as p/q
counted notes a minute. This file adds to `model.py` (which is not edited) the explicit reading of
that text and the documents of the five operations `model.py` does not cover (`grid`, `resolve`,
`reexpress`, `locate`, `offset`), with Python `Fraction` only: no floats, no engine code and no Rust
reference model. `generate_fixtures_0_5.py` derives every fixture of `fixtures/contract-0.5/` from it.

Standard library only. Nothing here reads or writes a file or starts a process.
"""
from fractions import Fraction as F

from model import (D127, TL, ce, fl, fr, instant_time, position, unavailable, unit_frames,
                   window_ticks, coord_doc)


# ----------------------------------------------------------------------------- the tempo
def tempo_fraction(text):
    """The exact tempo of a tempo text, read by an explicit grammar (never by `Fraction(text)`).

    `digits "/" digits` is numerator over denominator; `digits [ "." digits ]` is the digits over ten to
    the number of decimal places. The denominator of a ratio must not be zero."""
    if "/" in text:
        numerator, denominator = text.split("/")
        assert numerator.isascii() and numerator.isdigit(), text
        assert denominator.isascii() and denominator.isdigit(), text
        assert int(denominator) != 0, text
        return F(int(numerator), int(denominator))
    whole, point, decimals = text.partition(".")
    assert whole.isascii() and whole.isdigit() and decimals.isascii(), text
    assert (decimals.isdigit() if point else decimals == ""), text
    return F(int(whole + decimals), 10 ** len(decimals))


class TL5(TL):
    """A timeline whose tempo is a decimal or a ratio text, read by `tempo_fraction`."""

    def __init__(s, tempo, note, num, den, grouping, rate, dotted=False):
        TL.__init__(s, "1", note, num, den, grouping, rate, dotted)
        s.tempo_text = tempo
        s.tempo = tempo_fraction(tempo)
        # The same lengths as `TL`, from the exact tempo.
        from model import NOTE
        v = NOTE[note] * (F(3, 2) if dotted else 1)
        s.W = 60 * F(rate) / (s.tempo * v)
        s.L = [s.W * g / den for g in grouping]
        s.S = []
        acc = F(0)
        for length in s.L:
            s.S.append(acc)
            acc += length
        s.B = s.W * num / den


# ----------------------------------------------------------------------------- shared pieces
def boundary(t, nearest=False):
    """A bar or span boundary: the floor, the remainder and, only with rounding, the nearest frame."""
    t = F(t)
    f = fl(t)
    d = {"frame": str(f), "remainder": fr(t - f)}
    if nearest:
        d["nearestFrame"] = str(fl(t + F(1, 2)))
    return d


def reach_of(tl, coordinate, divs):
    """The requested divisions available in the coordinate's span that reach its fraction."""
    avail = [d for d in sorted(set(divs)) if d <= tl.L[coordinate[1] - 1]]
    return [d for d in avail if (F(coordinate[2]) * d).denominator == 1]


def point_at(tl, t, divs=(), nearest=False):
    """The position document of an exact time, with the divisions that reach its coordinate."""
    return position(tl, t, reach_of(tl, tl.coord(F(t)), divs), nearest)


# ----------------------------------------------------------------------------- grid
def grid_doc(tl, start, count, divs=(), nearest=False, version="0.5"):
    """The `grid-result` document for `count` bars from bar `start`."""
    lo, hi = (start - 1) * tl.B, (start - 1 + count) * tl.B
    first, end = ce(lo), ce(hi)
    bars = []
    for b in range(start, start + count):
        origin = (b - 1) * tl.B
        spans = [{"span": i + 1,
                  "start": boundary(origin + tl.S[i], nearest),
                  "end": boundary(origin + tl.S[i] + tl.L[i], nearest)} for i in range(tl.n)]
        bars.append({"bar": b, "start": boundary(origin, nearest), "end": boundary(b * tl.B, nearest),
                     "beatSpans": spans})
    positions = [point_at(tl, tl.time(b, sp, x), divs, nearest) for (b, sp, x, _) in window_ticks(tl, divs, lo, hi)]
    return {"kind": "grid-result", "version": version,
            "range": {"startBar": start, "barCount": count, "firstFrame": str(first),
                      "endFrameExclusive": str(end), "frameCount": str(end - first)},
            "bars": bars, "positions": positions, "unavailableSpans": unavailable(tl, divs)}


# ----------------------------------------------------------------------------- resolve and reexpress
def resolve_doc(tl, coordinates, divs=(), nearest=False, version="0.5"):
    """The `resolve-result` document: each coordinate's exact time."""
    points = [point_at(tl, tl.time(*c), divs, nearest) for c in coordinates]
    return {"kind": "resolve-result", "version": version, "points": points,
            "unavailableSpans": unavailable(tl, divs)}


def reexpress_doc(tl, instants, rates, version="0.5"):
    """The `reexpress-result` document: each instant's elapsed seconds and its time at each rate."""
    points = []
    for inst in instants:
        t, _ = instant_time(tl, inst)
        seconds = t / tl.rate
        at_rates = []
        for rate in rates:
            at = seconds * rate
            f = fl(at)
            at_rates.append({"sampleRate": rate, "time": {"frame": str(f), "remainder": fr(at - f)},
                             "frames": [str(f)] if at == f else [str(f), str(f + 1)]})
        points.append({"elapsedSeconds": fr(seconds), "atRates": at_rates})
    return {"kind": "reexpress-result", "version": version, "points": points}


# ----------------------------------------------------------------------------- locate and offset
def locate_doc(tl, instants, divs=(), nearest=False, version="0.5"):
    """The `locate-result` document for times that are frames, frames with a remainder or seconds
    (no quantizing: the request carries no divisions here)."""
    assert not divs, "quantizing is not derived here"
    located = []
    for inst in instants:
        t, _ = instant_time(tl, inst)
        located.append({"point": point_at(tl, t, divs, nearest)})
    return {"kind": "locate-result", "version": version, "located": located,
            "unavailableSpans": unavailable(tl, divs)}


def offset_doc(tl, items, divs=(), nearest=False, version="0.5"):
    """The `offset-result` document; an item is (from coordinate, amount, unit) with a time unit."""
    points = []
    for origin, amount, unit in items:
        assert unit in ("frames", "seconds", "whole-notes", "bars"), unit
        t = tl.time(*origin) + F(amount) * unit_frames(tl, unit)
        assert t >= 0, "an offset before the origin is not derived here"
        points.append(point_at(tl, t, divs, nearest))
    return {"kind": "offset-result", "version": version, "points": points,
            "unavailableSpans": unavailable(tl, divs)}


# ----------------------------------------------------------------------------- the bound
def components(doc):
    """Every exact integer a document carries: frame addresses, counts and fraction parts, as
    canonical decimal strings of digits (bars, spans, divisions and rates are small JSON numbers)."""
    out = []

    def walk(x):
        if isinstance(x, dict):
            for v in x.values():
                walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)
        elif isinstance(x, str) and x.isascii() and x.isdigit():
            out.append(int(x))

    walk(doc)
    return out


def fits(doc):
    """Whether every required exact component is within 2^127 - 1 (the reduced-output bound)."""
    return max(components(doc), default=0) <= D127


# ----------------------------------------------------------------------------- primes
_BASES = (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53)


def is_prime(n):
    """Miller-Rabin with sixteen fixed bases (deterministic below 3.3 * 10^24, and a strong
    probable-prime test above it, which is all the threshold search needs)."""
    if n < 2:
        return False
    for p in _BASES:
        if n % p == 0:
            return n == p
    d, r = n - 1, 0
    while d % 2 == 0:
        d //= 2
        r += 1
    for a in _BASES:
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(r - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def prev_prime(n):
    """The largest prime at most n."""
    n = int(n)
    while not is_prime(n):
        n -= 1
    return n


def next_prime(n):
    """The smallest prime above n."""
    n = int(n) + 1
    while not is_prime(n):
        n += 1
    return n
