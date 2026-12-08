"""Random brute-force checks of the independent 0.4 model, and the contract's own numbers.

    python3 fixtures/derivation/check_model.py [--no-oracle] [--quick]

What it checks (every check raises on a failure and the script exits non-zero):

 A. window enumeration == brute force == count, adjacent windows tile (both assignment rules);
 B. the covering window filtered by exact time == a brute-force exact section;
 C. phase and unphase are exact inverses; phase is 0 at the anchor plus whole cycles;
 D. the terminal rule: the last tick's bin is below the endpoint, windows to the endpoint tile;
 E. coincidence: period == brute-force period, phase 0 at every point, a high-divisor count;
 F. every number the contract states for a fixture (docs/proposals/contract-0.4.md section 6)
    is reproduced by the documents that generate_fixtures.py builds;
 G. every raw case matches the code, field and rule of contract tables 2.8 and 6.4, every message
    is recorded in MESSAGES.md, and the derived-value claims of the raw cases hold in the model;
 H. the fixture files on disk are exactly what generate_fixtures.py renders now.

ORACLE (optional, read-only). Sections A, C and E also compare the model with the SHIPPED release
CLI (target/release/timetravel) on operations that existed before 0.4 only: `grid` (0.1), `locate`
and `offset` (0.3). The oracle is never used to produce an expectation; it only cross-checks the
model's coordinate rule, tick set and `offset` identity. It is skipped (loudly) if the binary is
missing or with --no-oracle. No 0.4 operation is ever sent to it.

Standard library only. Writes nothing.
"""
import json
import random
import subprocess
import sys
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import generate_fixtures as G  # noqa: E402
from model import *  # noqa: E402,F403

ROOT = HERE.parents[1]
CLI = ROOT / "target" / "release" / "timetravel"
QUICK = "--quick" in sys.argv
ORACLE = "--no-oracle" not in sys.argv and CLI.exists()
SCALE = 5 if QUICK else 1


def cli(req):
    p = subprocess.run([str(CLI)], input=json.dumps(req), capture_output=True, text=True)
    return json.loads(p.stdout if p.stdout.strip() else p.stderr)


TEMPI = [("120", "quarter", False), ("128", "quarter", False), ("133.3", "quarter", False),
         ("130", "quarter", False), ("60", "quarter", False), ("90.5", "eighth", False),
         ("100", "quarter", True), ("75", "half", False)]
METERS = [(4, 4, [1, 1, 1, 1]), (7, 8, [2, 2, 3]), (5, 4, [3, 2]), (3, 4, [1, 1, 1]), (6, 8, [3, 3]),
          (11, 8, [3, 3, 3, 2]), (4, 4, [2, 2]), (10, 8, [2, 3, 2, 3])]
RATES = [8000, 11025, 22050, 44100, 48000]
UNITS = ["frames", "seconds", "whole-notes", "bars", "spans"]


def rand_tl(rnd):
    t, n, d = rnd.choice(TEMPI)
    m = rnd.choice(METERS)
    return TL(t, n, m[0], m[1], m[2], rnd.choice(RATES), d)


def rand_divs(rnd):
    return [rnd.choice([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 16, 24, 30, 48, 60, 90, 120, 360, 1000, 2400])
            for _ in range(rnd.randint(1, 4))]


def show(title):
    print("-", title, flush=True)


# ----------------------------------------------------------------------------- A, B
def check_windows():
    rnd = random.Random(20261208)
    n = 0
    for it in range(1500 // SCALE):
        tl, divs = rand_tl(rnd), rand_divs(rnd)
        top = int(tl.B * rnd.choice([1, 2, 3]))
        a = rnd.randint(0, top)
        b = a + rnd.randint(0, int(tl.B))
        for assign in ("time", "nearest-frame"):
            lo, hi = interval(a, b, assign)
            w = window_ticks(tl, divs, lo, hi)
            assert w == brute_ticks(tl, divs, lo, hi), (it, assign)
            assert count_ticks(tl, divs, lo, hi) == len(w), (it, assign)
            n += 1
    show(f"window == brute force == count on {n} random windows")
    t = 0
    for it in range(400 // SCALE):
        tl, divs = rand_tl(rnd), rand_divs(rnd)
        cuts = sorted(rnd.randint(0, int(tl.B * 3)) for _ in range(rnd.randint(2, 5)))
        for assign in ("time", "nearest-frame"):
            whole = window_ticks(tl, divs, *interval(cuts[0], cuts[-1], assign))
            parts = []
            for x, y in zip(cuts, cuts[1:]):
                parts += window_ticks(tl, divs, *interval(x, y, assign))
            assert [p[:3] for p in parts] == [p[:3] for p in whole]
            assert len({p[:3] for p in parts}) == len(parts)
            assert sum(count_ticks(tl, divs, *interval(x, y, assign)) for x, y in zip(cuts, cuts[1:])) == len(whole)
            t += 1
    show(f"adjacent windows tile, counts add up, on {t} random partitions")
    ok = 0
    for it in range(600 // SCALE):
        tl, divs = rand_tl(rnd), rand_divs(rnd)
        a = F(rnd.randint(0, int(tl.B * 3) * 7), 7)
        b = a + F(rnd.randint(1, int(tl.B) * 7), 7)
        w = window_ticks(tl, divs, *cut(tl, *interval(fl(a), ce(b), "time")))
        kept = [x[:3] for x in w if a <= tl.time(*x[:3]) < b]
        assert kept == [x[:3] for x in brute_ticks(tl, divs, a, b)], it
        ok += 1
    show(f"covering window [floor a, ceil b) filtered by exact time == exact section on {ok} random sections")
    if not ORACLE:
        show("ORACLE SKIPPED: grid and locate cross-checks")
        return
    agree = 0
    for it in range(120 // SCALE):
        tl, divs = rand_tl(rnd), rand_divs(rnd)
        sb = rnd.randint(1, 3)
        g = cli({"version": "0.1", **tl.json(), "startBar": sb, "barCount": 3, "divisions": divs})
        if g.get("kind") != "grid-result":
            continue
        pos = {exact_time_of(p): (p["coordinate"]["bar"], p["coordinate"]["span"],
                                  F(int(p["coordinate"]["fraction"]["numerator"]),
                                    int(p["coordinate"]["fraction"]["denominator"])), p["divisions"])
               for p in g["positions"]}
        a = int(tl.time(sb, 1, 0)) + rnd.randint(0, int(tl.B))
        b = a + rnd.randint(0, int(tl.B))
        for assign in ("time", "nearest-frame"):
            lo, hi = interval(a, b, assign)
            if hi > tl.time(sb + 3, 1, 0):
                continue
            assert window_ticks(tl, divs, lo, hi) == [v for t_, v in sorted(pos.items()) if lo <= t_ < hi], it
            agree += 1
    show(f"[oracle] window ticks == the shipped grid's positions filtered by time: {agree} cases")
    good = 0
    for it in range(80 // SCALE):
        tl = rand_tl(rnd)
        ts = [F(rnd.randint(0, int(tl.B * 4) * 7), 7) for _ in range(6)]
        r = cli({"version": "0.3", "operation": "locate", **tl.json(),
                 "times": [{"frame": str(fl(t)), "remainder": fr(t - fl(t))} for t in ts]})
        assert r["kind"] == "locate-result", r
        for t, e in zip(ts, r["located"]):
            c = e["point"]["coordinate"]
            assert (c["bar"], c["span"], F(int(c["fraction"]["numerator"]), int(c["fraction"]["denominator"]))) == tl.coord(t)
            good += 1
    show(f"[oracle] model coordinate rule == shipped locate on {good} times")


# ----------------------------------------------------------------------------- C
def check_cycles():
    rnd = random.Random(20261209)
    rt = ev = 0
    amount = lambda: F(rnd.randint(1, 40), rnd.choice([1, 2, 3, 4, 5, 7, 8, 16, 1000]))
    for it in range(600 // SCALE):
        tl, unit, am = rand_tl(rnd), rnd.choice(UNITS), amount()
        ac = (rnd.randint(1, 6), rnd.randint(1, tl.n), F(rnd.randint(0, 6), 7))
        anchor = ("coord", ac)
        for _ in range(4):
            t = F(rnd.randint(0, int(tl.B * 8) * 5), 5)
            c, cyc, ph = phase_of(tl, am, unit, anchor, ("frame", fl(t), t - fl(t)))
            assert 0 <= ph < 1
            t2, c2 = unphase_of(tl, am, unit, anchor, cyc, ph)
            assert t2 == t and c2 == c, (it, unit)
            rt += 1
        for _ in range(4):
            cyc, ph = rnd.randint(-2, 6), F(rnd.randint(0, 11), 12)
            try:
                t, c = unphase_of(tl, am, unit, anchor, cyc, ph)
            except Err:
                continue
            _, cyc1, ph1 = phase_of(tl, am, unit, anchor, ("coord", c))
            assert (cyc1, ph1) == (cyc, ph), (it, unit)
            if ORACLE:
                r = cli({"version": "0.3", "operation": "offset", **tl.json(),
                         "items": [{"from": coord_doc(ac), "by": {"amount": fr((cyc + ph) * am), "unit": unit}}]})
                if r["kind"] == "offset-result":
                    assert exact_time_of(r["points"][0]) == t
                    ev += 1
                else:
                    assert r["rule"] == "before-origin" or r.get("code") == "limit-exceeded", r
    show(f"phase/unphase round trips both ways: {rt}")
    show((f"[oracle] unphase == shipped offset of the anchor by (cycle + phase) x length on {ev} targets"
          if ORACLE else "ORACLE SKIPPED: unphase == offset"))
    for it in range(300 // SCALE):
        tl, unit, am = rand_tl(rnd), rnd.choice(UNITS), amount()
        ac = (rnd.randint(1, 6), rnd.randint(1, tl.n), F(rnd.randint(0, 6), 7))
        for k in range(6):
            t, c = unphase_of(tl, am, unit, ("coord", ac), k, F(0))
            assert phase_of(tl, am, unit, ("coord", ac), ("coord", c))[1:] == (k, 0)
    show("phase is exactly 0 at the anchor plus whole cycles, never 1")


# ----------------------------------------------------------------------------- D
def check_terminal():
    rnd = random.Random(5150)
    cases = 0
    for it in range(400 // SCALE):
        tl = rand_tl(rnd)
        divs = [rnd.choice([1, 2, 3, 4, 5, 7, 12, 60, 360, 1000, 4000, 7000, 10000, 20000, 24000])
                for _ in range(rnd.randint(1, 3))]
        last = None
        for sp in range(tl.n - 1, -1, -1):
            avail = [d for d in divs if d <= tl.L[sp]]
            if avail:
                d = max(avail)
                last = tl.time(BAR_LIMIT, sp + 1, F(d - 1, d))
                break
        if last is None:
            continue
        assert last < tl.end_of_last_bar()
        for assign in ("time", "nearest-frame"):
            ep = endpoint(tl, assign)
            assert (fl(last) if assign == "time" else fl(last + F(1, 2))) <= ep - 1
            a = max(0, ep - rnd.randint(2, 6))
            whole = window_ticks(tl, divs, *cut(tl, *interval(a, ep, assign)))
            assert whole == brute_ticks(tl, divs, *cut(tl, *interval(a, ep, assign)))
            parts = []
            for x, y in zip(range(a, ep), range(a + 1, ep + 1)):
                parts += window_ticks(tl, divs, *cut(tl, *interval(x, y, assign)))
            assert [p[:3] for p in parts] == [w[:3] for w in whole]
            assert len({p[:3] for p in parts}) == len(parts)
            assert all(w[0] <= BAR_LIMIT for w in whole)
            assert count_cut(tl, divs, a, ep, assign) == len(whole)
            cases += 1
    show(f"terminal windows to the endpoint tile, equal brute force and count: {cases}")
    for it in range(400 // SCALE):
        tl = rand_tl(rnd)
        d = int(tl.L[-1])
        if d >= 1:
            assert tl.end_of_last_bar() - tl.time(BAR_LIMIT, tl.n, F(d - 1, d)) >= 1
    show("the last tick of the last span is at least one frame before L")


# ----------------------------------------------------------------------------- E
def check_coincidence():
    rnd = random.Random(20261210)
    amount = lambda: F(rnd.randint(1, 40), rnd.choice([1, 2, 3, 4, 5, 7, 8, 16, 1000]))
    n = 0
    for it in range(400 // SCALE):
        tl = rand_tl(rnd)
        cycles = [(amount(), rnd.choice(UNITS)) for _ in range(rnd.randint(1, 4))]
        ac = (rnd.randint(1, 3), 1, F(0))
        try:
            mode, P, pts = coincidence(tl, cycles, ("coord", ac), 4)
        except Err as e:
            assert e.kind == "unit-mix" and not tl.equal_spans()
            continue
        vals = ([F(a) for a, _ in cycles] if mode == "spans" else
                [a * (tl.L[0] if u == "spans" else unit_frames(tl, u)) for a, u in cycles])
        bp = brute_period(vals, 100000)
        if bp is not None:
            assert bp == P, (vals, bp, P)
        for t, c in pts:
            for a, u in cycles:
                assert phase_of(tl, a, u, ("coord", ac), ("coord", c))[2] == 0
        if ORACLE:
            for k, (t, c) in enumerate(pts):
                r = cli({"version": "0.3", "operation": "offset", **tl.json(),
                         "items": [{"from": coord_doc(ac), "by": {"amount": fr(k * P),
                                                                    "unit": "frames" if mode == "frames" else "spans"}}]})
                if "points" in r:
                    e = r["points"][0]["coordinate"]
                    assert (e["bar"], e["span"], F(int(e["fraction"]["numerator"]), int(e["fraction"]["denominator"]))) == c
        n += 1
    show(f"coincidence period == brute-force period, phase 0 at every point"
         f"{', points == shipped offset by k x P' if ORACLE else ''}: {n} requests")
    # the high-divisor count workload of contract 5.4 (computed there, reproduced here)
    vals = [int(x) for x in """332640 360360 393120 415800 443520 471240 480480 491400 498960 514080 524160 526680
    540540 554400 556920 574560 582120 589680 600600 604800 617760 622440 628320 637560 642600 655200 665280 685440
    687960 693000 695520 702240 706860 718200 720720 739200 742560 748440 753480 756000 766080 771120 772200 776160
    785400 786240 790020 803880 807840 813960 831600 856800 861840 887040 900900 907200 917280 926640 942480 957600
    960960 970200 982800 997920""".split()]
    assert len(vals) == 64
    qs = set()
    for d in vals:
        qs.update(divisors(d))
    per_span = span_count_ticks(TW_, vals, 0, F(0), F(1))
    assert len(qs) == 2039 and per_span == 28_428_240, (len(qs), per_span)
    assert sum(2 ** len(prime_factors(q)) for q in qs) == 36_693
    assert count_ticks(TW_, vals, F(0), F(4_000_000)) == 113_712_960
    show("high-divisor count workload: 2,039 denominators, 36,693 terms, 28,428,240 a span, 113,712,960 a bar")


TW_ = G.TW


# ----------------------------------------------------------------------------- F
def pos_brief(p):
    c = p["coordinate"]
    return (c["bar"], c["span"], F(int(c["fraction"]["numerator"]), int(c["fraction"]["denominator"])), exact_time_of(p))


def check_contract_numbers():
    G.build_all()
    fx = {f["name"]: f for f in G.FIXTURES}
    ex = lambda n: fx[n]["expected"]
    pos = lambda n: [pos_brief(p) for p in ex(n)["positions"]]
    pts = lambda n: [pos_brief(p) for p in ex(n)["points"]]
    ph = lambda n: [(int(p["cycle"]), F(int(p["phase"]["numerator"]), int(p["phase"]["denominator"]))) for p in ex(n)["points"]]
    co = lambda b, s, f=0: (b, s, F(f))
    L = G.LA
    assert G.TF.end_of_last_bar() == F(89_501_538_461) + F(7, 13) and L == 96_960_000_000
    assert G.TB.B == F(165375, 2) and G.TE.end_of_last_bar() == 73_075_078_125 and G.TA.B == 96000
    assert G.TC.B == 84000 and G.TG.B == 120000 and G.TW.B == 4_000_000

    # window
    p = ex("window-512-frame-block")["positions"]
    assert len(p) == 1 and p[0]["time"] == {"frame": "5167", "remainder": fr(F(31, 32))}
    assert p[0]["frames"] == ["5167", "5168"] and p[0]["nearestFrame"] == "5168" and p[0]["divisions"] == [4]
    assert p[0]["elapsedSeconds"] == fr(F(15, 128)) and ex("window-512-frame-block")["window"]["frameCount"] == "512"
    assert pos_brief(p[0])[:3] == (1, 1, F(1, 4))
    assert [(x[:3], int(x[3])) for x in pos("window-adjacent-blocks-tile-first")] == [((1, 1, F(1, 6)), 4000)]
    assert [(x[:3], int(x[3])) for x in pos("window-adjacent-blocks-tile-second")] == [((1, 1, F(1, 5)), 4800)]
    assert [x[:3] for x in pos("window-adjacent-blocks-tile-whole")] == [(1, 1, F(1, 6)), (1, 1, F(1, 5))]
    assert [q["divisions"] for q in ex("window-adjacent-blocks-tile-whole")["positions"]] == [[6], [5]]
    t = F(165375, 2)
    assert [len(ex(f"window-assign-by-nearest-frame-{a}-{s}")["positions"])
            for a in ("time", "nearest-frame") for s in ("first", "second")] == [1, 0, 0, 1]
    assert pos("window-assign-by-nearest-frame-time-first")[0][0:3] == (2, 1, 0)
    assert pos("window-assign-by-nearest-frame-nearest-frame-second")[0][3] == t
    assert ex("window-assign-by-nearest-frame-nearest-frame-second")["positions"][0]["nearestFrame"] == "82688"
    assert pos("window-over-a-bar-line-in-7-8") == [(2, 1, 0, 84000)]
    assert ex("window-over-a-bar-line-in-7-8")["positions"][0]["divisions"] == [2, 3]
    w5 = ex("window-inside-a-bar-too-dense-for-a-grid")
    assert [(x[:3], int(x[3])) for x in pos("window-inside-a-bar-too-dense-for-a-grid")] == [
        ((1, 1, F(124999, 125000)), 999992), ((1, 1, F(249999, 250000)), 999996), ((1, 2, F(0)), 1000000),
        ((1, 2, F(1, 250000)), 1000004), ((1, 2, F(1, 125000)), 1000008)], w5
    assert all(q["divisions"] == [250000] for q in w5["positions"]) and w5["window"]["frameCount"] == "20"
    assert count_ticks(G.TW, [250000], F(0), F(4_000_000)) == 1_000_000       # WI5c: the bar the grid refuses
    assert pos("window-empty") == [] and ex("window-empty")["window"]["frameCount"] == "0"
    assert [x[:3] for x in pos("window-at-the-origin-nearest-frame")] == [(1, 1, 0)]
    assert ex("window-at-the-origin-nearest-frame")["positions"][0]["nearestFrame"] == "0"
    assert [(x[:3], int(x[3])) for x in pos("window-at-the-origin-time")] == [((1, 2, 0), 24000)]
    sk = ex("window-skips-an-unavailable-division")
    assert len(sk["positions"]) == 9 and int(pos("window-skips-an-unavailable-division")[0][3]) == 48000
    assert [q["time"]["frame"] + "+" + q["time"]["remainder"]["numerator"] + "/" + q["time"]["remainder"]["denominator"]
            for q in sk["positions"]][:3] == ["48000+0/1", "48001+1/5", "48002+2/5"]
    assert sk["unavailableSpans"] == [{"division": 30000, "span": 2, "reason": "step-shorter-than-one-frame",
                                       "framesPerStep": fr(F(4, 5))}]
    wt1 = ex("window-last-tick-at-the-end-of-the-timeline")
    assert [(x[:3], int(x[3])) for x in pos("window-last-tick-at-the-end-of-the-timeline")] == [
        ((1010000, 4, F(11999, 12000)), L - 2), ((1010000, 4, F(23999, 24000)), L - 1)]
    assert wt1["window"]["frameCount"] == "2" and wt1["unavailableSpans"] == []
    assert [len(ex(f"window-terminal-tiles-{a}-{i}")["positions"]) for a, n in (("time", 2), ("nearest-frame", 3))
            for i in range(1, n + 1)] == [1, 1, 1, 1, 0]
    assert [q["nearestFrame"] for i in (1, 2) for q in ex(f"window-terminal-tiles-nearest-frame-{i}")["positions"]] == [
        str(L - 2), str(L - 1)]
    nw = ex("window-terminal-nearest-whole")["positions"]
    assert [q["nearestFrame"] for q in nw] == [str(L - 2), str(L - 1)] and len(nw) == 2
    N = 89_501_538_459
    wt3 = pos("window-last-tick-fractional-end-time")
    assert [(x[:3], x[3]) for x in wt3] == [((1010000, 4, F(22151, 22153)), N + F(155049, 287989)),
                                           ((1010000, 4, F(22152, 22153)), N + 1 + F(155060, 287989))]
    assert G.TF.end_of_last_bar() - wt3[1][3] == F(288000, 287989)
    assert [q["nearestFrame"] for q in ex("window-last-tick-fractional-end-nearest-frame")["positions"]] == [
        str(N + 1), str(N + 2)]
    assert endpoint(G.TF, "time") == N + 3 and endpoint(G.TF, "nearest-frame") == N + 4
    assert count_cut(G.TF, [22153], N + 2, N + 3, "time") == 0 and count_cut(G.TF, [22153], N + 3, N + 4, "nearest-frame") == 0
    tw = ex("window-two-ticks-in-one-sample")["positions"]
    assert [(q["coordinate"]["fraction"], q["time"]["frame"], q["frames"], q["divisions"]) for q in tw] == [
        (fr(F(1, 24000)), "1", ["1"], [24000]), (fr(F(1, 23999)), "1", ["1", "2"], [23999])]
    ob = pos("window-one-bar-divisions-5-6")
    assert len(ob) == 40 and ob[0][:3] == (5, 1, 0) and ex("window-one-bar-divisions-5-6")["positions"][0]["divisions"] == [5, 6]
    assert [(x[:3], int(x[3])) for x in (ob[1], ob[2], ob[-2], ob[-1])] == [
        ((5, 1, F(1, 6)), 388000), ((5, 1, F(1, 5)), 388800), ((5, 4, F(4, 5)), 475200), ((5, 4, F(5, 6)), 476000)]
    f_ = lambda n: [(q["coordinate"]["bar"], q["time"]["frame"], q["time"]["remainder"], q["nearestFrame"] if "nearestFrame" in q else None)
                    for q in ex(n)["positions"]]
    rem = lambda a, b: fr(F(a, b))
    assert [(x[1], x[2], x[3]) for x in f_("window-bar-line-dense-bins-nearest-frame-first")] == [
        ("82684", rem(511, 1280), "82684"), ("82685", rem(277, 640), "82685"), ("82686", rem(597, 1280), "82686")]
    assert [(x[1], x[2], x[3]) for x in f_("window-bar-line-dense-bins-nearest-frame-second")] == [
        ("82687", rem(1, 2), "82688"), ("82688", rem(683, 1280), "82689"), ("82689", rem(363, 640), "82690"),
        ("82690", rem(769, 1280), "82691")]
    assert [(x[1], x[2]) for x in f_("window-bar-line-dense-bins-time-first")] == [
        ("82684", rem(511, 1280)), ("82685", rem(277, 640)), ("82686", rem(597, 1280)), ("82687", rem(1, 2))]
    assert [(x[1], x[2]) for x in f_("window-bar-line-dense-bins-time-second")] == [
        ("82688", rem(683, 1280)), ("82689", rem(363, 640)), ("82690", rem(769, 1280)), ("82691", rem(203, 320))]
    b1 = pos("window-covering-bar-1-by-time")
    assert len(b1) == 17 and b1[-1][:3] == (2, 1, 0) and b1[-1][3] == t
    assert len([x for x in b1 if x[3] < t]) == 16
    b2 = pos("window-covering-bar-2-by-time")
    assert len(b2) == 16 and b2[0][:3] == (2, 1, 0) and b2[-1][:3] == (2, 4, F(3, 4))
    assert b2[-1][3] == 160207 + F(1, 32) and all(x[3] >= t for x in b2)
    # CT1: every window fixture, as a count, equals the length of its positions (derived, not stored)
    for n, f in fx.items():
        if f["folder"] == "window":
            r = f["request"]
            tl = None
            for cand in (G.TA, G.TB, G.TC, G.TE, G.TF, G.TG, G.TW):
                if cand.json() == {k: r[k] for k in ("tempo", "meter", "beatGrouping", "sampleRate")}:
                    tl = cand
            assert tl is not None, n
            a, b = int(r["window"]["firstFrame"]), int(r["window"]["endFrameExclusive"])
            assert count_cut(tl, r["divisions"], a, b, r.get("assign", "time")) == len(f["expected"]["positions"]), n
    # counts
    cn = lambda n: ex(n)["count"]
    assert [cn(n) for n in ("count-a-bar-the-window-refuses", "count-without-expanding", "count-no-division-available",
                            "count-empty-window", "count-assign-nearest-frame-boundary", "count-covering-bar-1-by-time",
                            "count-two-ticks-in-one-sample", "count-8-bars-divisions-5-6", "count-32-bars-divisions-5-6",
                            "count-at-the-materialization-cap", "count-just-above-the-cap", "count-terminal-time",
                            "count-terminal-nearest-whole")] == [
        "1000000", "4000008000000", "0", "0", "1", "17", "2", "320", "1280", "200000", "200040", "2", "2"]
    assert len(ex("count-no-division-available")["unavailableSpans"]) == 4
    assert ex("count-without-expanding")["window"]["frameCount"] == "4000000000000"
    assert 1_000_000 + 250_000 + 3 - 250_000 - 1 - 1 + 1 == 1_000_002 and 1_000_002 * 4 * 1_000_000 == 4_000_008_000_000
    # the figures of contract 3.2: bar 1 exact is 16, the slack window holds the downbeat
    assert count_cut(G.TB, [4], 82687, 82688) == 1 and count_ticks(G.TB, [4], F(0), t) == 16

    # phase
    summ = lambda n: {k: ex(n).get(k) for k in ("cycleFrames", "loopCycles", "loopFrames")}
    none = {"cycleFrames": None, "loopCycles": None, "loopFrames": None}
    assert summ("phase-three-beat-cycle-in-4-4") == {"cycleFrames": fr(72000), "loopCycles": "1", "loopFrames": "72000"}
    assert ph("phase-three-beat-cycle-in-4-4") == [(0, 0), (1, 0), (1, F(5, 6))]
    assert summ("phase-cycle-between-frames") == {"cycleFrames": fr(F(441, 10)), "loopCycles": "10", "loopFrames": "441"}
    assert ph("phase-cycle-between-frames") == [(93, F(3, 4))]
    assert summ("phase-dotted-quarter-over-7-8")["cycleFrames"] == fr(36000)
    assert ph("phase-dotted-quarter-over-7-8") == [(2, F(1, 3)), (7, 0)]
    assert ph("phase-dotted-quarter-with-anchor") == [(1, F(2, 3)), (6, F(1, 3)), (-1, F(1, 3))]
    assert summ("phase-span-cycle-uneven-meter") == none and ph("phase-span-cycle-uneven-meter") == [(2, F(1, 2))]
    assert summ("phase-two-span-cycle-in-2-3-2-3") == none
    assert ph("phase-two-span-cycle-in-2-3-2-3") == [(0, F(1, 2)), (1, 0), (1, F(3, 4)), (2, 0)]
    assert summ("phase-two-span-cycle-in-2-3-2-3-as-frames") == {"cycleFrames": fr(60000), "loopCycles": "1", "loopFrames": "60000"}
    assert [p[1] for p in ph("phase-two-span-cycle-in-2-3-2-3-as-frames")] == [F(2, 5), 0, F(7, 10), 0]
    assert [x[3] for x in pts_ph("phase-two-span-cycle-in-2-3-2-3-as-frames", fx)] == [24000, 60000, 102000, 120000]
    assert summ("phase-bar-cycle-counted-in-spans") == {"cycleFrames": fr(84000), "loopCycles": "1", "loopFrames": "84000"}
    assert ph("phase-bar-cycle-counted-in-spans") == [(0, F(5, 6)), (1, 0), (1, F(2, 3))]
    assert phase_of(G.TC, F(1), "bars", ORIGIN, C(1, 3, F(1, 2)))[1:] == (0, F(11, 14))      # the 1-bar comparison
    assert summ("phase-loop-of-82687-and-a-half-frames") == {"cycleFrames": fr(t), "loopCycles": "2", "loopFrames": "165375"}
    assert ph("phase-loop-of-82687-and-a-half-frames") == [
        (0, 0), (0, F(165374, 165375)), (1, F(1, 165375)), (1, F(165373, 165375)), (2, 0), (2, F(2, 165375)), (1, 0)]
    assert [pos_ph(p)[:3] for p in ex("phase-loop-of-82687-and-a-half-frames")["points"]] == [
        (1, 1, 0), (1, 4, F(165371, 165375)), (2, 1, F(4, 165375)), (2, 4, F(165367, 165375)), (3, 1, 0),
        (3, 1, F(8, 165375)), (2, 1, 0)]
    assert ph("phase-just-below-one-and-at-the-boundary") == [(0, F(95999, 96000)), (1, 0), (1, F(1, 96000))]
    assert ph("phase-negative-cycles") == [(-1, 0), (-1, F(1, 2)), (0, 0), (1, 0)]
    assert [pos_ph(p) for p in ex("phase-instant-as-seconds")["points"]] == [(1, 2, F(1, 15))]
    assert ph("phase-instant-as-seconds") == [(0, F(4, 15))]
    # unphase
    up = ex("unphase-loop-does-not-drift")
    assert [q["time"]["frame"] + "+" + q["time"]["remainder"]["numerator"] + "/" + q["time"]["remainder"]["denominator"]
            for q in up["points"]] == ["0+0/1", "82687+1/2", "165375+0/1", "248062+1/2", "826875+0/1", "82687500+0/1",
                                       "83514292312+1/2"]
    assert [q["nearestFrame"] for q in up["points"]] == ["0", "82688", "165375", "248063", "826875", "82687500", "83514292313"]
    assert (up["points"][-1]["coordinate"]["bar"], up["points"][-1]["coordinate"]["span"]) == (1010000, 1)
    assert [F(82688 * k) - pos_brief(q)[3] for k, q in zip((0, 1, 2, 3, 10, 1000, 1009999), up["points"])] == [
        0, F(1, 2), 1, F(3, 2), 5, 500, F(1009999, 2)]
    assert F(82688 * 1009999) - pos_brief(up["points"][-1])[3] == F(1009999, 2) == 504999 + F(1, 2)
    assert summ("unphase-loop-does-not-drift") == {"cycleFrames": fr(t), "loopCycles": "2", "loopFrames": "165375"}
    assert [x[:3] for x in pts("unphase-inverse-of-phase-three-beat")] == [(1, 1, 0), (1, 4, 0), (2, 2, F(1, 2))]
    assert [(x[:3], x[3]) for x in pts("unphase-inverse-of-phase-loop")] == [
        ((2, 1, F(4, 165375)), F(82688)), ((3, 1, 0), F(165375)), ((2, 1, 0), t)]
    assert [(x[:3], x[3]) for x in pts("unphase-negative-cycle")] == [((1, 3, 0), F(48000))]
    assert [(x[:3], x[3]) for x in pts("unphase-span-cycle-uneven-meter")] == [
        ((1, 2, 0), 24000), ((1, 3, 0), 48000), ((2, 1, 0), 84000), ((2, 2, 0), 108000), ((3, 1, 0), 168000), ((3, 3, 0), 216000)]
    assert summ("unphase-span-cycle-uneven-meter") == none
    sv = ex("unphase-sevenths-of-a-bar-reach-division-7")
    assert summ("unphase-sevenths-of-a-bar-reach-division-7")["loopCycles"] == "2" and \
        summ("unphase-sevenths-of-a-bar-reach-division-7")["loopFrames"] == "23625"
    assert [x[:3] for x in pts("unphase-sevenths-of-a-bar-reach-division-7")] == [
        (1, 1, 0), (1, 1, F(4, 7)), (1, 2, F(1, 7)), (1, 2, F(5, 7)), (1, 3, F(2, 7)), (1, 3, F(6, 7)), (1, 4, F(3, 7)), (2, 1, 0)]
    assert [x[3] for x in pts("unphase-sevenths-of-a-bar-reach-division-7")][1::2] == [
        11812 + F(1, 2), 35437 + F(1, 2), 59062 + F(1, 2), t]
    assert all(q["divisions"] == [7] for q in sv["points"]) and sv["points"][1]["nearestFrame"] == "11813"
    # coincidence
    cp = lambda n: ({k: ex(n).get(k) for k in ("periodFrames", "periodSeconds", "periodSpans")})
    assert cp("coincidence-3-against-4")["periodFrames"] == fr(96000) and cp("coincidence-3-against-4")["periodSeconds"] == fr(2)
    assert [x[3] for x in pts("coincidence-3-against-4")] == [0, 96000, 192000]
    assert (cp("coincidence-two-thirds-and-three-quarters-of-a-bar")["periodFrames"],
            cp("coincidence-two-thirds-and-three-quarters-of-a-bar")["periodSeconds"]) == (fr(576000), fr(12))
    assert [(x[0], x[3]) for x in pts("coincidence-two-thirds-and-three-quarters-of-a-bar")] == [(1, 0), (7, 576000), (13, 1152000)]
    c3 = cp("coincidence-half-second-and-beat-at-128")
    assert (c3["periodFrames"], c3["periodSeconds"]) == (fr(330750), fr(F(15, 2)))
    assert [(x[:3], x[3]) for x in pts("coincidence-half-second-and-beat-at-128")] == [((1, 1, 0), 0), ((5, 1, 0), 330750), ((9, 1, 0), 661500)]
    c4 = cp("coincidence-between-frames")
    assert (c4["periodFrames"], c4["periodSeconds"]) == (fr(F(496125, 2)), fr(F(45, 8)))
    assert [(x[:3], x[3]) for x in pts("coincidence-between-frames")] == [((1, 1, 0), 0), ((4, 1, 0), F(248062) + F(1, 2)), ((7, 1, 0), 496125)]
    assert [q["nearestFrame"] for q in ex("coincidence-between-frames")["points"]][1] == "248063"
    assert ex("coincidence-between-frames")["points"][1]["frames"] == ["248062", "248063"]
    c5 = cp("coincidence-spans-in-7-8-whole-bars")
    assert (c5["periodSpans"], c5["periodFrames"], c5["periodSeconds"]) == (fr(6), fr(168000), fr(F(7, 2)))
    assert [(x[:3], x[3]) for x in pts("coincidence-spans-in-7-8-whole-bars")] == [((1, 1, 0), 0), ((3, 1, 0), 168000), ((5, 1, 0), 336000)]
    c6 = cp("coincidence-spans-in-7-8-not-whole-bars")
    assert c6 == {"periodFrames": None, "periodSeconds": None, "periodSpans": fr(4)}
    assert [(x[:3], x[3]) for x in pts("coincidence-spans-in-7-8-not-whole-bars")] == [((1, 1, 0), 0), ((2, 2, 0), 108000), ((3, 3, 0), 216000)]
    assert cp("coincidence-period-only")["periodFrames"] == fr(96000) and ex("coincidence-period-only")["points"] == []
    assert [x[:3] for x in pts("coincidence-from-an-anchor")] == [(1, 2, 0), (1, 3, 0), (1, 4, 0)]
    assert [x[3] for x in pts("coincidence-from-an-anchor")] == [24000, 48000, 72000]
    assert cp("coincidence-from-an-anchor")["periodFrames"] == fr(24000)
    b0 = cp("coincidence-period-beyond-the-timeline-count-0")
    assert (b0["periodFrames"], b0["periodSeconds"]) == (fr(192_000_000_000), fr(4_000_000))
    assert ex("coincidence-period-beyond-the-timeline-count-0")["points"] == []
    assert [x[:3] for x in pts("coincidence-period-beyond-the-timeline-count-1")] == [(1, 1, 0)]
    ev = cp("coincidence-spans-and-time-in-even-spans")
    assert (ev["periodFrames"], ev["periodSeconds"], ev["periodSpans"]) == (fr(24000), fr(F(1, 2)), None)
    assert [x[:3] for x in pts("coincidence-spans-and-time-in-even-spans")] == [(1, 1, 0), (1, 2, 0), (1, 3, 0)]
    show("every number the contract states for a fixture is reproduced")


def pos_ph(p):
    c = p["coordinate"]
    return (c["bar"], c["span"], F(int(c["fraction"]["numerator"]), int(c["fraction"]["denominator"])))


def pts_ph(name, fx):
    """Instants of a phase fixture as (bar, span, fraction, exact frame) from its request (frames form)."""
    out = []
    for q in fx[name]["request"]["points"]:
        c = q["coordinate"]
        t = G.TG.time(c["bar"], c["span"], F(int(c["fraction"]["numerator"]), int(c["fraction"]["denominator"])))
        out.append((c["bar"], c["span"], c["fraction"], t))
    return out


# ----------------------------------------------------------------------------- G
RAW_TABLE = {   # contract 6.4 / 2.8, typed from the contract: name -> (version, code, field, rule or limit)
    "window-end-before-first": ("0.4", "invalid-field", "window.endFrameExclusive", "allowed-range"),
    "window-beyond-the-endpoint-time": ("0.4", "limit-exceeded", "window.endFrameExclusive", "bar-number"),
    "window-beyond-the-endpoint-nearest-frame": ("0.4", "limit-exceeded", "window.endFrameExclusive", "bar-number"),
    "window-beyond-the-endpoint-fractional-end": ("0.4", "limit-exceeded", "window.endFrameExclusive", "bar-number"),
    "count-beyond-the-endpoint-time": ("0.4", "limit-exceeded", "window.endFrameExclusive", "bar-number"),
    "count-beyond-the-endpoint-nearest-frame": ("0.4", "limit-exceeded", "window.endFrameExclusive", "bar-number"),
    "window-assign-not-allowed": ("0.4", "invalid-field", "assign", "allowed-value"),
    "window-first-frame-sign": ("0.4", "invalid-field", "window.firstFrame", "decimal-text"),
    "window-one-beyond-the-positions-limit": ("0.4", "limit-exceeded", None, "positions"),
    "window-control-grid-for-the-bar-is-refused": ("0.4", "limit-exceeded", None, "positions"),
    "window-with-grid-field": ("0.4", "invalid-field", "startBar", "unknown-field"),
    "window-5001-bars-over-the-cap": ("0.4", "limit-exceeded", None, "positions"),
    "count-with-frame-rounding": ("0.4", "invalid-field", "frameRounding", "unknown-field"),
    "phase-zero-cycle": ("0.4", "invalid-field", "cycleLength.amount", "greater-than-zero"),
    "phase-negative-cycle": ("0.4", "invalid-field", "cycleLength.amount.numerator", "decimal-text"),
    "phase-unit-not-allowed": ("0.4", "invalid-field", "cycleLength.unit", "allowed-value"),
    "phase-instant-item-form": ("0.4", "invalid-field", "points[0]", "item-form"),
    "phase-instant-beyond-the-last-bar": ("0.4", "limit-exceeded", "points[0]", "bar-number"),
    "phase-cycle-index-beyond-bound": ("0.4", "unrepresentable-value", "points[0]", "exact-value-bound"),
    "unphase-phase-one": ("0.4", "invalid-field", "items[0].phase", "allowed-range"),
    "unphase-phase-negative": ("0.4", "invalid-field", "items[0].phase.numerator", "decimal-text"),
    "unphase-cycle-plus-sign": ("0.4", "invalid-field", "items[0].cycle", "decimal-text"),
    "unphase-missing-phase": ("0.4", "invalid-field", "items[0].phase", "required"),
    "unphase-before-origin": ("0.4", "invalid-field", "items[0].cycle", "before-origin"),
    "unphase-bar-beyond-the-limit": ("0.4", "limit-exceeded", "items[0].cycle", "bar-number"),
    "coincidence-no-cycles": ("0.4", "invalid-field", "cycleLengths", "allowed-range"),
    "coincidence-too-many-cycles": ("0.4", "limit-exceeded", "cycleLengths", "cycles-per-request"),
    "coincidence-count-over-limit": ("0.4", "limit-exceeded", "count", "coincidence-count"),
    "coincidence-count-negative": ("0.4", "invalid-field", "count", "allowed-range"),
    "coincidence-zero-cycle": ("0.4", "invalid-field", "cycleLengths[0].amount", "greater-than-zero"),
    "coincidence-unit-mix": ("0.4", "invalid-field", "cycleLengths[1].unit", "unit-mix"),
    "coincidence-period-beyond-bound": ("0.4", "unrepresentable-value", "cycleLengths", "exact-value-bound"),
    "coincidence-point-beyond-the-last-bar": ("0.4", "limit-exceeded", "count", "bar-number"),
    "operation-window-in-0-3-request": ("0.3", "invalid-field", "operation", "allowed-value"),
    "operation-phase-in-0-2-request": ("0.2", "invalid-field", "operation", "allowed-value"),
    "operation-count-in-0-1-request": ("0.1", "invalid-field", "operation", "unknown-field"),
    "operation-not-in-0-4": ("0.4", "invalid-field", "operation", "allowed-value"),
    "grid-0-4-error-carries-0-4": ("0.4", "invalid-field", "startBar", "positive-whole-number"),
}


def check_raw():
    fx = {f["name"]: f for f in G.FIXTURES}
    raw = {n: f for n, f in fx.items() if f["folder"] == "raw"}
    assert set(raw) == set(RAW_TABLE), set(raw) ^ set(RAW_TABLE)
    for n, (version, code, field, key) in RAW_TABLE.items():
        e = raw[n]["expected"]
        assert e["version"] == version and e["code"] == code and e.get("field") == field, n
        assert key in (e.get("rule"), e.get("limit", {}).get("name")), n
        if "limit" in e:
            assert e["limit"] == {"positions": {"name": "positions", "value": "200000"},
                                  "bar-number": {"name": "bar-number", "value": "1010000"},
                                  "cycles-per-request": {"name": "cycles-per-request", "value": "16"},
                                  "coincidence-count": {"name": "coincidence-count", "value": "1000"},
                                  "exact-value-bound": {"name": "exact-integer-magnitude", "value": str(D127)}}[key], n
    messages = (HERE / "MESSAGES.md").read_text(encoding="utf-8")
    for f in list(raw.values()) + G.changed_version_files():
        e = f["expected"]
        for k in ("message", "suggestion"):
            if k in e and e["code"] != "unsupported-version":
                assert e[k] in messages, (f["name"], e[k])
    # claims about derived values, from the model
    TA, TB, TC, TE, TF, TW = G.TA, G.TB, G.TC, G.TE, G.TF, G.TW
    assert TE.coord(TE.end_of_last_bar())[0] == BAR_LIMIT + 1
    assert endpoint(TF, "nearest-frame") == endpoint(TF, "time") + 1 and endpoint(TA, "nearest-frame") == endpoint(TA, "time") + 1
    assert 96000 * D127 > D127 and F(1, D127).denominator == D127
    assert unphase_of(TA, F(1), "bars", ORIGIN, 1009999, F(0))[1][0] == BAR_LIMIT
    assert unphase_of(TA, F(1), "bars", ORIGIN, 1010000, F(0))[1][0] == BAR_LIMIT + 1
    try:
        unphase_of(TA, F(1), "bars", ORIGIN, -1, F(1, 2))
        raise AssertionError("expected before-origin")
    except Err as e_:
        assert e_.kind == "before-origin"
    try:
        coincidence(TC, [(F(1), "spans"), (F(1, 2), "seconds")], ORIGIN, 3)
        raise AssertionError("expected unit-mix")
    except Err as e_:
        assert e_.kind == "unit-mix"
    assert coincidence(TA, [(F(1), "spans"), (F(1, 2), "seconds")], ORIGIN, 3)[0] == "frames"       # equal spans: no unit-mix
    P = frac_lcm(F(10 ** 20 + 39), F(10 ** 20 + 129))
    assert P == 10000000000000000016800000000000000005031 and P > D127
    _, _, pts_ = coincidence(TA, [(F(2000), "bars")], ORIGIN, 506)
    assert pts_[505][1][0] == BAR_LIMIT + 1 and all(c[0] <= BAR_LIMIT for _, c in pts_[:505])
    assert count_cut(TA, [6], 0, 800_000_000) == 200_000 and count_cut(TA, [6], 0, 800_000_001) == 200_001
    assert count_cut(TA, [5, 6], 0, 5001 * 96000) == 200_040
    for n in ("window-beyond-the-endpoint-time", "window-beyond-the-endpoint-nearest-frame"):
        assert int(raw[n]["request"]["window"]["endFrameExclusive"]) == endpoint(TA, raw[n]["request"]["assign"]) + 1
    assert int(raw["window-beyond-the-endpoint-fractional-end"]["request"]["window"]["endFrameExclusive"]) == endpoint(TF, "time") + 1
    # the pinned operation messages equal the shipped fixtures' (read-only)
    for name, text in [("operation-not-in-0-3", G.OPS_03), ("operation-not-in-0-2", G.OPS_02),
                       ("operation-in-0-1-request", G.M_UNKNOWN_V1)]:
        old = json.loads((ROOT / "fixtures" / "raw" / f"{name}.json").read_text(encoding="utf-8"))
        assert old["expected"]["message"] == text, name
    show("raw cases match contract tables 2.8 and 6.4; messages recorded; derived-value claims hold")


# ----------------------------------------------------------------------------- H
def check_files():
    n = 0
    for f in G.FIXTURES + G.changed_version_files():
        path = ROOT / "fixtures" / f["folder"] / f"{f['name']}.json"
        assert path.read_text(encoding="utf-8") == G.render(f), f"{path} differs from what the generator renders"
        d = json.loads(path.read_text(encoding="utf-8"))
        assert d["name"] == f["name"] and d["expected"] == f["expected"]
        n += 1
    show(f"{n} fixture files on disk equal what generate_fixtures.py renders and parse as JSON")


def main():
    print("oracle:", "release CLI (read-only, operations before 0.4 only)" if ORACLE else "OFF", flush=True)
    check_contract_numbers()
    check_raw()
    check_files()
    check_windows()
    check_cycles()
    check_terminal()
    check_coincidence()
    print("check_model: all checks passed")


if __name__ == "__main__":
    main()
