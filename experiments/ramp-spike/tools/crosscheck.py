"""Cross-check of the Rust lattice against the Python generator.

    python3 crosscheck.py RUST_INTERNAL.json

The Rust layer (`ramp-spike --internal --out FILE`) writes, for every case, rate and q, the sum
of the 64 lattice values a_i computed in integers. This script recomputes the same sums with
`gen.py` (Fractions) and reports any difference. Two separate implementations of the lattice
must agree.
"""

import json
import sys

import gen


def main(path):
    with open(path) as handle:
        doc = json.load(handle)
    bad = 0
    checked = 0
    for row in doc["lattice"]:
        case, rate, q = row["map"].split("-")
        m = gen.ramp_map(case, int(rate), int(q[1:]))
        want = sum(s["a"] for s in m["segments"])
        checked += 1
        if want != row["a_sum"]:
            bad += 1
            print("DIFFERENT", row["map"], "rust", row["a_sum"], "python", want)
    print("lattice cross-check: %d maps compared, %d different" % (checked, bad))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
