"""Finding G1: `grid` refuses a bar whose required outputs all fit, where `resolve` answers.

The smallest request found in the distinct-integer-tempo family: a 28-segment map of
one 4/4 bar per segment at 48 kHz (tempos 100, 101, ..., 127 quarter-note BPM), and a
`grid` of one bar, bar 28, with no divisions.

Contract expectation (docs/wire-reference.md, "Magnitude" and "The bound applies to
required reduced outputs only"): only a required output whose reduced numerator or
denominator is above 2^127 - 1 is `unrepresentable-value`; a wide intermediate alone
never refuses. A `grid` answer writes, for every bar and beat span, a whole frame and
an exact remainder, each reduced.

Observed (shipped 0.8): `grid` answers `unrepresentable-value`, rule `exact-value-bound`,
although `resolve` answers the start of bar 28 and the start of bar 29 (the end of the
grid bar) with every reported component below the bound. The start of bar 29 taken as
ONE fraction has a 39-digit numerator, which is above the bound; the whole frame and
the remainder written separately are not.

Usage: python3 g1_repro.py [path-to-timetravel-binary]
Exit code 0 when the finding reproduces, 1 when it does not.
"""

import json
import subprocess
import sys
from fractions import Fraction as F

BOUND = 2**127 - 1
SEGMENTS = 28
BAR = 28
RATE = 48000


def timeline():
    body = {
        "tempo": {"value": "100", "note": "quarter"},
        "meter": {"numerator": 4, "denominator": 4},
        "beatGrouping": [1, 1, 1, 1],
        "sampleRate": RATE,
        "changes": [
            {
                "at": {"bar": b},
                "tempo": {"value": str(100 + b - 1), "note": "quarter"},
                "meter": {"numerator": 4, "denominator": 4},
                "beatGrouping": [1, 1, 1, 1],
            }
            for b in range(2, SEGMENTS + 1)
        ],
    }
    return body


def grid_request():
    request = {"version": "0.8", "operation": "grid", "startBar": BAR, "barCount": 1, "divisions": []}
    request.update(timeline())
    return request


def resolve_request(bar):
    request = {
        "version": "0.8",
        "operation": "resolve",
        "points": [{"bar": bar, "span": 1, "fraction": {"numerator": "0", "denominator": "1"}}],
        "divisions": [],
    }
    request.update(timeline())
    return request


def run(binary, request):
    done = subprocess.run(
        [binary], input=json.dumps(request, separators=(",", ":")), capture_output=True, text=True, timeout=60
    )
    return done.returncode, done.stdout.strip(), done.stderr.strip()


def oracle_start(bar):
    """Exact start of a bar, as one Fraction (4/4 at 48 kHz, tempo 100 + k - 1 in bar k)."""
    total = F(0)
    for k in range(1, bar):
        total += F(4 * 60 * RATE) / F(100 + k - 1)
    return total


def fits(value):
    return abs(value.numerator) <= BOUND and value.denominator <= BOUND


def main():
    binary = sys.argv[1] if len(sys.argv) > 1 else "target/release/timetravel"
    ok = True

    code, out, err = run(binary, grid_request())
    refused = code != 0
    error = json.loads(err) if refused and err else {}
    print("grid, bar %d of a %d-segment map: exit %d" % (BAR, SEGMENTS, code))
    print("  error:", json.dumps({k: error.get(k) for k in ("code", "rule", "limit")}))
    ok &= refused and error.get("code") == "unrepresentable-value" and error.get("rule") == "exact-value-bound"

    for bar in (BAR, BAR + 1):
        code, out, err = run(binary, resolve_request(bar))
        answer = json.loads(out)
        point = answer["points"][0]
        time = point["time"]
        parts = [int(time["frame"]), int(time["remainder"]["numerator"]), int(time["remainder"]["denominator"])]
        print("resolve start of bar %d: exit %d, kind %s, components fit: %s" % (bar, code, answer["kind"], all(x <= BOUND for x in parts)))
        ok &= code == 0 and answer["kind"] == "resolve-result" and all(x <= BOUND for x in parts)

    for bar in (BAR, BAR + 1):
        start = oracle_start(bar)
        print(
            "oracle start of bar %d as one fraction: numerator %d digits, denominator %d digits, fits: %s"
            % (bar, len(str(start.numerator)), len(str(start.denominator)), fits(start))
        )
    # the whole frame and the remainder of the start of bar 29 each fit, the single fraction does not
    start = oracle_start(BAR + 1)
    frame = start.numerator // start.denominator
    remainder = start - frame
    parts_fit = frame <= BOUND and fits(remainder)
    print("start of bar %d: whole frame and remainder fit separately: %s; one fraction fits: %s" % (BAR + 1, parts_fit, fits(start)))
    ok &= parts_fit and not fits(start)

    print("G1 reproduces" if ok else "G1 does NOT reproduce")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
