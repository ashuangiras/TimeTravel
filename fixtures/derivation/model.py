"""Independent exact-fraction model of the TimeTravel 0.4 contract.

This file implements `window`, `count`, `phase`, `unphase` and `coincidence` the way
docs/proposals/contract-0.4.md (revision 3) specifies them, with Python `Fraction` only (no floats,
no engine code, no Rust reference model), plus brute-force variants that `check_model.py` uses to
check the fast paths. `generate_fixtures.py` derives every committed fixture expectation from it.

Standard library only. Nothing here reads or writes a file or starts a process.

Vocabulary used below (contract 6): a timeline is `TL`; "frames" are samples; a time is an exact
`Fraction` of frames from the origin; a coordinate is `(bar, span, fraction)` with 1-based bar and
span; `L`, the end of the supported timeline, is the end of bar 1,010,000.
"""
import json
from fractions import Fraction as F
from math import gcd

NOTE = {"whole": F(1), "half": F(1, 2), "quarter": F(1, 4), "eighth": F(1, 8),
        "sixteenth": F(1, 16), "thirty-second": F(1, 32)}
D127 = 2 ** 127 - 1          # the largest exact integer a required output may hold
BAR_LIMIT = 1_010_000        # the last bar a coordinate can name


def fl(x):
    """Floor of an exact number, as an int."""
    x = F(x)
    return x.numerator // x.denominator


def ce(x):
    """Ceiling of an exact number, as an int."""
    x = F(x)
    return -((-x.numerator) // x.denominator)


def lcm(a, b):
    return a // gcd(a, b) * b


class TL:
    """A timeline: tempo, meter, beat grouping and sample rate, all exact."""

    def __init__(s, tempo, note, num, den, grouping, rate, dotted=False):
        s.tempo_text, s.note, s.dotted = tempo, note, dotted
        s.tempo = F(tempo)
        v = NOTE[note] * (F(3, 2) if dotted else 1)
        s.rate = rate
        s.W = 60 * F(rate) / (s.tempo * v)           # one whole note, in frames
        s.num, s.den, s.g = num, den, list(grouping)
        s.n = len(grouping)                            # beat spans in a bar
        s.L = [s.W * g / den for g in grouping]        # span lengths in frames
        s.S = []                                       # span starts within a bar
        acc = F(0)
        for length in s.L:
            s.S.append(acc)
            acc += length
        s.B = s.W * num / den                          # one bar, in frames

    def json(s):
        t = {"value": s.tempo_text, "note": s.note}
        if s.dotted:
            t["dotted"] = True
        return {"tempo": t, "meter": {"numerator": s.num, "denominator": s.den},
                "beatGrouping": s.g, "sampleRate": s.rate}

    def time(s, b, sp, f):
        """Exact time of the coordinate (bar b, span sp, fraction f)."""
        return (b - 1) * s.B + s.S[sp - 1] + F(f) * s.L[sp - 1]

    def coord(s, t):
        """The coordinate of an exact time (a boundary belongs to the later span or bar)."""
        t = F(t)
        b = fl(t / s.B) + 1
        r = t - (b - 1) * s.B
        sp = max(i for i in range(s.n) if s.S[i] <= r)
        return (b, sp + 1, (r - s.S[sp]) / s.L[sp])

    def count_of(s, c):
        """The span count of a coordinate: (bar-1) * n + (span-1) + fraction."""
        b, sp, f = c
        return (b - 1) * s.n + (sp - 1) + F(f)

    def coord_of_count(s, c):
        c = F(c)
        b = fl(c / s.n) + 1
        r = c - (b - 1) * s.n
        i = fl(r)
        return (b, i + 1, r - i)

    def equal_spans(s):
        return len(set(s.g)) == 1

    def end_of_last_bar(s):
        """L: the exact end of the supported timeline (an exact fraction of frames)."""
        return BAR_LIMIT * s.B


# ----------------------------------------------------------------------------- documents
def fr(x):
    """A reduced fraction as the wire writes it."""
    x = F(x)
    return {"numerator": str(x.numerator), "denominator": str(x.denominator)}


def coord_doc(c):
    return {"bar": c[0], "span": c[1], "fraction": fr(c[2])}


def position(tl, t, reach=(), nearest=False):
    """A position document; `nearestFrame` only when `nearest`."""
    t = F(t)
    f = fl(t)
    r = t - f
    d = {"coordinate": coord_doc(tl.coord(t)),
         "time": {"frame": str(f), "remainder": fr(r)},
         "elapsedSeconds": fr(t / tl.rate),
         "frames": [str(f)] if r == 0 else [str(f), str(f + 1)]}
    if nearest:
        d["nearestFrame"] = str(fl(t + F(1, 2)))
    d["divisions"] = list(reach)
    return d


def unavailable(tl, divs):
    """Requested divisions with a step shorter than one frame in a span, by division then span."""
    out = []
    for d in sorted(set(divs)):
        for sp in range(tl.n):
            if tl.L[sp] < d:
                out.append({"division": d, "span": sp + 1, "reason": "step-shorter-than-one-frame",
                            "framesPerStep": fr(tl.L[sp] / d)})
    return out


def compact(o):
    return json.dumps(o, separators=(",", ":"))


def exact_time_of(position_doc):
    """The exact time (a Fraction) that a position document carries."""
    t = position_doc["time"]
    rem = t["remainder"]
    return F(int(t["frame"])) + F(int(rem["numerator"]), int(rem["denominator"]))


# ----------------------------------------------------------------------------- window
def interval(a, b, assign):
    """The exact-time interval [lo, hi) of a window of whole frames [a, b).

    `time`: [a, b). `nearest-frame`: [a - 1/2, b - 1/2). Clipped at the origin (no tick below 0)."""
    a, b = F(a), F(b)
    if assign == "nearest-frame":
        a, b = a - F(1, 2), b - F(1, 2)
    return max(a, F(0)), b


def span_fractions(tl, divs, sp, f_lo, f_hi):
    """The distinct fractions of span sp (0-based) in [f_lo, f_hi), each with the available
    requested divisions that reach it (enumeration, as contract 2.3 specifies)."""
    avail = [d for d in sorted(set(divs)) if d <= tl.L[sp]]
    found = {}
    for d in avail:
        for j in range(ce(d * f_lo), ce(d * f_hi)):
            found.setdefault(F(j, d), None)
    out = []
    for x in sorted(found):
        out.append((x, [d for d in avail if (x * d).denominator == 1]))
    return out


def clip(tl, b, sp, lo, hi):
    """The part of span sp (0-based) of bar b inside [lo, hi), as fractions of the span, or None."""
    S = (b - 1) * tl.B + tl.S[sp]
    L = tl.L[sp]
    f_lo = max(F(0), (lo - S) / L)
    f_hi = min(F(1), (hi - S) / L)
    return (f_lo, f_hi) if f_lo < f_hi else None


def window_ticks(tl, divs, lo, hi):
    """Clipped enumeration: the ticks with exact time in [lo, hi), in musical order."""
    out = []
    if hi <= lo:
        return out
    b0 = fl(lo / tl.B) + 1
    b1 = ce(hi / tl.B)
    for b in range(b0, b1 + 1):
        for sp in range(tl.n):
            c = clip(tl, b, sp, lo, hi)
            if c is None:
                continue
            for x, reach in span_fractions(tl, divs, sp, *c):
                out.append((b, sp + 1, x, reach))
    return out


def brute_ticks(tl, divs, lo, hi):
    """Brute force: every tick of every bar overlapping [lo, hi), filtered by exact time, no clipping."""
    out = {}
    if hi <= lo:
        return []
    b0 = fl(lo / tl.B) + 1
    b1 = ce(hi / tl.B) + 1
    for b in range(b0, b1 + 1):
        for sp in range(tl.n):
            avail = [d for d in sorted(set(divs)) if d <= tl.L[sp]]
            for d in avail:
                for j in range(d):
                    x = F(j, d)
                    t = tl.time(b, sp + 1, x)
                    if lo <= t < hi:
                        out[(b, sp + 1, x)] = [e for e in avail if (x * e).denominator == 1]
    return [(b, s, x, r) for (b, s, x), r in sorted(out.items())]


def endpoint(tl, assign):
    """The largest legal exclusive integer end of a window: ceil(L) for `time`,
    ceil(L + 1/2) for `nearest-frame` (contract 2.3, the terminal window)."""
    L = tl.end_of_last_bar()
    return ce(L) if assign == "time" else ce(L + F(1, 2))


def cut(tl, lo, hi):
    """Tick membership is restricted to exact source times in [0, L)."""
    return max(F(lo), F(0)), min(F(hi), tl.end_of_last_bar())


def touched(tl, lo, hi):
    """The (1-based) span numbers that the exact interval, cut to [0, L), overlaps in some bar."""
    lo, hi = cut(tl, lo, hi)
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


def unavailable_touched(tl, divs, spans):
    return [e for e in unavailable(tl, divs) if e["span"] in spans]


def window_doc(tl, divs, a, b, assign="time", rounding=False):
    """The `window-result` document for the whole-frame window [a, b)."""
    lo, hi = cut(tl, *interval(a, b, assign))
    nearest = rounding or assign == "nearest-frame"
    pos = [position(tl, tl.time(b_, s, x), r, nearest) for (b_, s, x, r) in window_ticks(tl, divs, lo, hi)]
    return {"kind": "window-result", "version": "0.4",
            "window": {"firstFrame": str(a), "endFrameExclusive": str(b), "frameCount": str(b - a)},
            "positions": pos, "unavailableSpans": unavailable_touched(tl, divs, touched(tl, lo, hi))}


# ----------------------------------------------------------------------------- count
def prime_factors(q):
    ps, p = [], 2
    while p * p <= q:
        if q % p == 0:
            ps.append(p)
            while q % p == 0:
                q //= p
        p += 1
    if q > 1:
        ps.append(q)
    return ps


def divisors(q):
    ds = [1]
    p = 2
    n = q
    while p * p <= n:
        if n % p == 0:
            e = 0
            while n % p == 0:
                n //= p
                e += 1
            ds = [d * p ** k for d in ds for k in range(e + 1)]
        p += 1
    if n > 1:
        ds = [d * k for d in ds for k in (1, n)]
    return ds


def coprime_in(q, lo, hi):
    """Number of p in [lo, hi), 0 <= lo <= hi <= q, with gcd(p, q) = 1 (gcd(0, 1) = 1),
    as an alternating sum over the squarefree divisors of q (Moebius)."""
    ps = prime_factors(q)
    total = 0
    for mask in range(1 << len(ps)):
        e, sign = 1, 1
        for i, p in enumerate(ps):
            if mask >> i & 1:
                e *= p
                sign = -sign
        total += sign * ((hi - 1) // e - (lo - 1) // e)
    return total


def span_count_ticks(tl, divs, sp, f_lo, f_hi):
    """Distinct ticks of span sp (0-based) in the clipped fractions [f_lo, f_hi), by reduced denominator."""
    avail = [d for d in sorted(set(divs)) if d <= tl.L[sp]]
    qs = set()
    for d in avail:
        qs.update(divisors(d))
    total = 0
    for q in qs:
        lo, hi = ce(q * f_lo), ce(q * f_hi)
        if hi > lo:
            total += coprime_in(q, lo, hi)
    return total


def count_ticks(tl, divs, lo, hi):
    """Distinct ticks with exact time in [lo, hi): whole bars once, the end bars clipped."""
    if hi <= lo:
        return 0
    b_first = fl(lo / tl.B) + 1
    b_last = ce(hi / tl.B)
    m_lo = ce(lo / tl.B) + 1
    m_hi = fl(hi / tl.B)
    per_bar = sum(span_count_ticks(tl, divs, sp, F(0), F(1)) for sp in range(tl.n))
    full = max(0, m_hi - m_lo + 1)
    total = full * per_bar
    for b in sorted({b_first, b_last}):
        if full and m_lo <= b <= m_hi:
            continue
        for sp in range(tl.n):
            c = clip(tl, b, sp, lo, hi)
            if c is not None:
                total += span_count_ticks(tl, divs, sp, *c)
    return total


def count_cut(tl, divs, a, b, assign="time"):
    """The count of the whole-frame window [a, b) under an assignment rule (cut to [0, L))."""
    lo, hi = cut(tl, *interval(a, b, assign))
    return count_ticks(tl, divs, lo, hi)


def count_doc(tl, divs, a, b, assign="time"):
    """The `count-result` document."""
    lo, hi = cut(tl, *interval(a, b, assign))
    return {"kind": "count-result", "version": "0.4",
            "window": {"firstFrame": str(a), "endFrameExclusive": str(b), "frameCount": str(b - a)},
            "count": str(count_ticks(tl, divs, lo, hi)),
            "unavailableSpans": unavailable_touched(tl, divs, touched(tl, lo, hi))}


# ----------------------------------------------------------------------------- durations, instants
def unit_frames(tl, unit):
    return {"frames": F(1), "seconds": F(tl.rate), "whole-notes": tl.W, "bars": tl.B}[unit]


def instant_time(tl, inst):
    """inst: ('coord', (b, s, f)) | ('frame', f, r) | ('seconds', x). Returns (time, coordinate)."""
    if inst[0] == "coord":
        c = inst[1]
        return tl.time(*c), (c[0], c[1], F(c[2]))
    t = F(inst[1]) + F(inst[2]) if inst[0] == "frame" else F(inst[1]) * tl.rate
    return t, tl.coord(t)


def C(b, s, f=0):
    return ("coord", (b, s, F(f)))


def FR(f, r=0):
    return ("frame", f, F(r))


def SEC(x):
    return ("seconds", F(x))


ORIGIN = C(1, 1)


def inst_json(inst):
    """The request JSON of an instant: exactly one of coordinate, frame (+remainder), seconds."""
    if inst[0] == "coord":
        return {"coordinate": coord_doc(inst[1])}
    if inst[0] == "frame":
        d = {"frame": str(inst[1])}
        if inst[2] != 0:
            d["remainder"] = fr(inst[2])
        return d
    return {"seconds": fr(inst[1])}


def dur(amount, unit):
    """A cycle length as the wire writes it."""
    return {"amount": fr(amount), "unit": unit}


class Err(Exception):
    """A request the contract refuses at the derived-value step (kind, field)."""

    def __init__(s, kind, field):
        super().__init__(kind, field)
        s.kind, s.field = kind, field


# ----------------------------------------------------------------------------- phase and unphase
def cycle_summary(tl, amount, unit):
    """cycleFrames (a Fraction) in the supported cases (contract 2.5), else None:
    a time unit; spans with all spans equal; spans with a whole multiple of the spans in a bar."""
    amount = F(amount)
    if unit != "spans":
        return amount * unit_frames(tl, unit)
    if tl.equal_spans():
        return amount * tl.L[0]
    if amount.denominator == 1 and amount.numerator % tl.n == 0:
        return amount / tl.n * tl.B
    return None


def pdoc_cycle(tl, amount, unit):
    """The cycle-summary fields (cycleFrames, loopCycles, loopFrames), or {} when unsupported."""
    c = cycle_summary(tl, amount, unit)
    d = {}
    if c is not None:
        d["cycleFrames"] = fr(c)
        d["loopCycles"] = str(c.denominator)
        d["loopFrames"] = str(c.numerator)
    return d


def phase_of(tl, amount, unit, anchor, inst):
    """(coordinate, cycle index, phase) of an instant. `spans` counts span progress."""
    ta, ca = instant_time(tl, anchor)
    t, c = instant_time(tl, inst)
    if unit == "spans":
        x = (tl.count_of(c) - tl.count_of(ca)) / F(amount)
    else:
        x = (t - ta) / (F(amount) * unit_frames(tl, unit))
    cyc = fl(x)
    return c, cyc, x - cyc


def unphase_of(tl, amount, unit, anchor, cyc, ph):
    """(exact time, coordinate) of cycle `cyc` at phase `ph`, from the exact anchor."""
    ta, ca = instant_time(tl, anchor)
    x = F(cyc) + F(ph)
    if unit == "spans":
        n = tl.count_of(ca) + x * F(amount)
        if n < 0:
            raise Err("before-origin", "items.cycle")
        c = tl.coord_of_count(n)
        return tl.time(*c), c
    t = ta + x * F(amount) * unit_frames(tl, unit)
    if t < 0:
        raise Err("before-origin", "items.cycle")
    return t, tl.coord(t)


def phase_doc(tl, amount, unit, anchor, insts):
    """The `phase-result` document."""
    pts = []
    for i in insts:
        c, cyc, ph = phase_of(tl, amount, unit, anchor, i)
        pts.append({"coordinate": coord_doc(c), "cycle": str(cyc), "phase": fr(ph)})
    return {"kind": "phase-result", "version": "0.4", **pdoc_cycle(tl, amount, unit), "points": pts}


def unphase_doc(tl, amount, unit, anchor, items, divs=(), nearest=False):
    """The `unphase-result` document; items are (cycle index, phase) pairs."""
    pts = []
    for cyc, ph in items:
        t, c = unphase_of(tl, amount, unit, anchor, cyc, ph)
        avail = [d for d in sorted(set(divs)) if d <= tl.L[c[1] - 1]]
        reach = [d for d in avail if (F(c[2]) * d).denominator == 1]
        pts.append(position(tl, t, reach, nearest))
    return {"kind": "unphase-result", "version": "0.4", **pdoc_cycle(tl, amount, unit),
            "points": pts, "unavailableSpans": unavailable(tl, divs)}


# ----------------------------------------------------------------------------- coincidence
def frac_lcm(a, b):
    """lcm of two positive fractions: lcm(numerators) / gcd(denominators), in lowest terms."""
    a, b = F(a), F(b)
    return F(lcm(a.numerator, b.numerator), gcd(a.denominator, b.denominator))


def coincidence(tl, cycles, anchor, count):
    """cycles: [(amount, unit)]. Returns (mode, period in that mode, [(time, coordinate)]).

    mode "spans" works in span counts (all cycles in spans, unequal grouping); mode "frames" works
    in frames. Mixing spans with another unit in an unequal grouping raises Err("unit-mix")."""
    spans = [u == "spans" for _, u in cycles]
    if any(spans) and not all(spans) and not tl.equal_spans():
        raise Err("unit-mix", "cycleLengths")
    if all(spans) and not tl.equal_spans():
        mode = "spans"
        vals = [F(a) for a, _ in cycles]
    else:
        mode = "frames"
        vals = [F(a) * (tl.L[0] if u == "spans" else unit_frames(tl, u)) for a, u in cycles]
    P = vals[0]
    for v in vals[1:]:
        P = frac_lcm(P, v)
    ta, ca = instant_time(tl, anchor)
    pts = []
    for k in range(count):
        if mode == "frames":
            t = ta + k * P
            c = tl.coord(t)
        else:
            c = tl.coord_of_count(tl.count_of(ca) + k * P)
            t = tl.time(*c)
        pts.append((t, c))
    return mode, P, pts


def coincidence_doc(tl, cycles, anchor, count, divs=(), nearest=False):
    """The `coincidence-result` document (period fields only in the supported cases)."""
    mode, P, pts = coincidence(tl, cycles, anchor, count)
    d = {"kind": "coincidence-result", "version": "0.4"}
    constant = None
    if mode == "frames":
        constant = P
    elif P.denominator == 1 and P.numerator % tl.n == 0:
        constant = P / tl.n * tl.B
    if constant is not None:
        d["periodFrames"] = fr(constant)
        d["periodSeconds"] = fr(constant / tl.rate)
    if all(u == "spans" for _, u in cycles):
        d["periodSpans"] = fr(P if mode == "spans" else P / tl.L[0])
    d["points"] = []
    for t, c in pts:
        avail = [x for x in sorted(set(divs)) if x <= tl.L[c[1] - 1]]
        d["points"].append(position(tl, t, [x for x in avail if (F(c[2]) * x).denominator == 1], nearest))
    d["unavailableSpans"] = unavailable(tl, divs)
    return d


def brute_period(vals, limit=100000):
    """Smallest P > 0 that is a whole multiple of every value, by scanning multiples of vals[0]."""
    for k in range(1, limit):
        P = k * vals[0]
        if all((P / v).denominator == 1 for v in vals):
            return P
    return None
