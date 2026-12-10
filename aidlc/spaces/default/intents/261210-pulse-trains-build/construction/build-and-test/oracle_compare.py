"""Compare the PT2, PT13 and GV1 expected literals of the tests with the independent oracle.

Run from the repository root:  PYTHONDONTWRITEBYTECODE=1 python3 <this file>

It reads (never writes) the literal tables PT2_PULSES and PT13_PULSES and the GV1 values from
`crates/timetravel-cli/tests/agreement.rs` and the tables PT2 and PT13 of
`crates/timetravel-engine/tests/pulses.rs`, computes the same cases with the exact-Fraction model of
`pulse_oracle.py` (which shares no code with the engine and does not run it here), and compares every
field: cycle, time (frame and remainder), coordinate, elapsed seconds and the frames pair.
Exit 0 when every literal equals the oracle value.
"""
import math
import re
import sys
from fractions import Fraction as F
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
ORACLE_DIR = ROOT / "aidlc/spaces/default/intents/261209-pulse-trains-a2/inception/contract-design"
sys.path.insert(0, str(ORACLE_DIR))
import pulse_oracle as O  # noqa: E402

TUPLE = re.compile(
    r'\(\s*"(-?\d+)",\s*"(-?\d+)",\s*"(\d+)",\s*"(\d+)",\s*(-?\d+),\s*(\d+),\s*"(\d+)",\s*"(\d+)",\s*"(-?\d+)",\s*"(\d+)",\s*&\[([^\]]*)\](?:,\s*"[^"]*")?\s*\)'
)


def table(path, name):
    text = path.read_text()
    start = text.index(f"const {name}: &[")
    end = text.index("];", start)
    rows = []
    for m in TUPLE.finditer(text[start:end]):
        cycle, frame, rn, rd, bar, span, fn, fd, sn, sd, frames = m.groups()
        frames = tuple(int(x) for x in re.findall(r'"(-?\d+)"', frames))
        rows.append((int(cycle), int(frame), int(rn), int(rd), int(bar), int(span), int(fn), int(fd), int(sn), int(sd), frames))
    return rows


def oracle_rows(m, unit, period, anchor, a, b):
    st = m.starts()
    rows = []
    for k, t, c in m.pulses(unit, period, anchor, a, b, "time"):
        fl = math.floor(t)
        rem = t - fl
        sec = t / O.SR
        frames = (fl,) if rem == 0 else (fl, fl + 1)
        rows.append((k, fl, rem.numerator, rem.denominator, c[0], c[1], c[2].numerator, c[2].denominator,
                     sec.numerator, sec.denominator, frames))
    return rows


def main():
    agreement = ROOT / "crates/timetravel-cli/tests/agreement.rs"
    pulses = ROOT / "crates/timetravel-engine/tests/pulses.rs"
    ok = True
    cases = [
        ("PT2", O.MAP_TEMPO, "PT2_PULSES", "PT2", (0, 330000)),
        ("PT13", O.MAP_RATIO, "PT13_PULSES", "PT13", (-86400, 260000)),
    ]
    for label, m, a_name, p_name, (a, b) in cases:
        want = oracle_rows(m, "whole-notes", F(3, 8), F(0), a, b)
        for where, got in (("agreement.rs " + a_name, table(agreement, a_name)), ("pulses.rs " + p_name, table(pulses, p_name))):
            same = got == want
            ok = ok and same
            print(f"{label}: {where}: {len(got)} rows, oracle {len(want)} rows -> {'EQUAL' if same else 'DIFFERENT'}")
            if not same:
                for g, w in zip(got, want):
                    if g != w:
                        print("   literal", g, "\n   oracle ", w)
                        break
        # the count a `pulse-count` answers
        n = m.count("whole-notes", F(3, 8), F(0), a, b)
        print(f"{label}: oracle count {n} == {len(want)} rows: {n == len(want)}")
        ok = ok and n == len(want)

    # GV1: resolve of five coordinates on the ratio-tempo map with a change at bar 3
    m = O.MAP_RATIO
    st = m.starts()
    points = [(0, 1, F(0)), (0, 4, F(1, 2)), (3, 1, F(0)), (3, 3, F(1, 2)), (4, 1, F(0))]
    want = []
    for bar, span, frac in points:
        t = m.coord_time(bar, span, frac, st)
        fl = math.floor(t)
        rem = t - fl
        want.append((fl, rem.numerator, rem.denominator))
    literal = [(-86400, 0, 1), (-10800, 0, 1), (172800, 0, 1), (232125, 75, 89), (248305, 55, 89)]
    text = agreement.read_text()
    in_test = all(
        f'("{f}", "{n}", "{d}")' in text for f, n, d in literal
    )
    same = want == literal
    ok = ok and same and in_test
    print(f"GV1: oracle {want}")
    print(f"GV1: literals {literal} -> {'EQUAL' if same else 'DIFFERENT'}; all five present in agreement.rs: {in_test}")
    print("RESULT:", "every literal equals the oracle" if ok else "MISMATCH")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
