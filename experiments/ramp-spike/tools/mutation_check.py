"""Mutation check (plan step 6): the comparison and the limit check must be able to fail.

Run from the repository root (needs the release CLI):
    PYTHONDONTWRITEBYTECODE=1 python3 experiments/ramp-spike/tools/mutation_check.py

Three mutations are applied in memory (no mutated copy of any tool exists on disk, so there is
nothing to discard), each against the shipped CLI, and each must be detected:

  M1  one oracle fraction altered (the length of bar 10 gains 1/10^6 frame): the per-bar scan of
      `resolve` must report (c) oracle mismatches from bar 11 on;
  M2  one tempo string altered so that it is not the intended value (a different tempo): the
      parse-back self-test must stop the run;
  M3  tempo strings written unreduced and scaled by 10^7 (the pre-reduction form): the limit
      check must flag them as class (a) input-limit failures, and the probe must show the shipped
      tool refuses the same string for the same rule.
"""

import sys
import time
from fractions import Fraction as F
from pathlib import Path

import gen
import oracle
import run

CLI = str(run.REPO / "target/release/timetravel")


def m1():
    original = oracle.Map.bar_len

    def altered(self, bar):
        value = original(self, bar)
        return value + F(1, 10**6) if bar == 10 else value

    oracle.Map.bar_len = altered
    try:
        m = gen.ramp_map("R1", 48000, 8)
        res, _ = run.scan(CLI, m, "resolve-start", time.monotonic() + 300)
    finally:
        oracle.Map.bar_len = original
    ok = res["mismatch"] > 0 and res["statuses"][:10] == "o" * 10 and "X" in res["statuses"][10:]
    print("M1 oracle fraction altered: statuses %s ... (c)=%d -> %s" % (res["statuses"][:14], res["mismatch"], "DETECTED" if ok else "NOT DETECTED"))
    if res["mismatch_examples"]:
        print("   first difference: bar %d: %s" % (res["mismatch_examples"][0]["bar"], res["mismatch_examples"][0]["diffs"][:1]))
    return ok


def m2():
    original = gen.tempo_string

    def altered(tempo):
        return original(F(tempo) + 1)  # a string for a different tempo

    gen.tempo_string = altered
    try:
        try:
            run.selftest_strings()
            detected = False
        except SystemExit as stop:
            detected = True
            print("M2 tempo string altered: parse-back self-test stopped the run: %s" % stop)
    finally:
        gen.tempo_string = original
    print("M2 -> %s" % ("DETECTED" if detected else "NOT DETECTED"))
    return detected


def m3():
    original = gen.tempo_string
    gen.tempo_string = lambda t: "%d/%d" % (F(t).numerator * 10**7, F(t).denominator * 10**7)
    try:
        m = gen.ramp_map("R1", 48000, 8)
        probe = run.input_limit_probe(CLI, m) if m["input_limit_failures"] else None
    finally:
        gen.tempo_string = original
    ok = bool(m["input_limit_failures"]) and probe is not None and probe["probe"]["same_rule_and_field"]
    if probe:
        print(
            "M3 unreduced strings: %d of %d steps fail the written limits (first: step %d, %s, %r); engine probe: %s %s at %s"
            % (
                probe["steps_failing"],
                probe["of_steps"],
                probe["first_step"],
                probe["first_rule"],
                probe["first_text"],
                probe["probe"]["engine_code"],
                probe["probe"]["engine_rule_or_limit"],
                probe["probe"]["engine_field"],
            )
        )
    print("M3 -> %s" % ("DETECTED" if ok else "NOT DETECTED"))
    return ok


def main():
    results = [m1(), m2(), m3()]
    print("mutation check: %d of 3 mutations detected" % sum(results))
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())
