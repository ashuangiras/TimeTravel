"""Known-answer tests of the independent Fraction oracle and of the comparison.

Written BEFORE oracle.py exists (plan step 2). Expected values are:
  * the scheduling experiment's literal tables (Scenario A and B), derived there with Python
    fractions and not with the engine;
  * the worked fixtures of the repository (model-derived, read-only here);
  * the documented refusal reach of distinct tempos (wire reference, "An accumulated
    remainder can be unrepresentable").

Run from the repository root:
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s experiments/ramp-spike/tools -p 'test_*.py'
"""

import copy
import glob
import json
import os
import unittest
from fractions import Fraction as F

import oracle

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
BOUND = 2**127 - 1


def frac(n, d=1):
    return {"numerator": str(n), "denominator": str(d)}


def coord(bar, span=1, n=0, d=1):
    return {"bar": bar, "span": span, "fraction": frac(n, d)}


def tempo(text):
    return {"value": text, "note": "quarter"}


def meter(n, d):
    return {"numerator": n, "denominator": d}


def change(bar, text, n, d, grouping):
    return {"at": {"bar": bar}, "tempo": tempo(text), "meter": meter(n, d), "beatGrouping": grouping}


def scenario_a():
    # 48 kHz, 120 BPM 4/4 from bar 1, 90 BPM 7/8 [2,2,3] from bar 3.
    return {
        "version": "0.8",
        "tempo": tempo("120"),
        "meter": meter(4, 4),
        "beatGrouping": [1, 1, 1, 1],
        "sampleRate": 48000,
        "changes": [change(3, "90", 7, 8, [2, 2, 3])],
    }


def scenario_b():
    # 140 BPM 4/4 [2,2], 90 BPM 7/8 [3,2,2] from bar 3.
    return {
        "version": "0.8",
        "tempo": tempo("140"),
        "meter": meter(4, 4),
        "beatGrouping": [2, 2],
        "sampleRate": 48000,
        "changes": [change(3, "90", 7, 8, [3, 2, 2])],
    }


class GeometryTests(unittest.TestCase):
    def test_scenario_a_bar_and_span_starts(self):
        m = oracle.Map.from_request(scenario_a())
        # scheduling experiment OLD_TABLE: (3,1)=192,000 (3,2)=224,000 (3,3)=256,000,
        # (4,1)=304,000 (5,1)=416,000 (6,1)=528,000, and bar 0 at -96,000.
        self.assertEqual(m.bar_start(0), F(-96000))
        self.assertEqual(m.bar_start(1), F(0))
        self.assertEqual(m.bar_start(2), F(96000))
        self.assertEqual(m.bar_start(3), F(192000))
        self.assertEqual(m.bar_start(4), F(304000))
        self.assertEqual(m.bar_start(5), F(416000))
        self.assertEqual(m.bar_start(6), F(528000))
        self.assertEqual(m.coord_time(3, 2, F(0)), F(224000))
        self.assertEqual(m.coord_time(3, 3, F(0)), F(256000))

    def test_scenario_b_bar_starts_are_exact_fractions(self):
        m = oracle.Map.from_request(scenario_b())
        # Wire reference worked example: bar 3 = 1,152,000/7, bar 4 = 1,936,000/7,
        # bar 5 = 2,720,000/7, bar 0 = -576,000/7; 2.1 sits at 576,000/7 = 82,285 5/7.
        self.assertEqual(m.bar_start(2), F(576000, 7))
        self.assertEqual(m.bar_start(3), F(1152000, 7))
        self.assertEqual(m.bar_start(4), F(1936000, 7))
        self.assertEqual(m.bar_start(5), F(2720000, 7))
        self.assertEqual(m.bar_start(0), F(-576000, 7))


class FixtureAgreementTests(unittest.TestCase):
    """The oracle reproduces the worked fixtures, field by field."""

    def check_files(self, pattern, min_files):
        files = sorted(glob.glob(os.path.join(ROOT, pattern)))
        self.assertGreaterEqual(len(files), min_files, pattern)
        skipped = []
        for path in files:
            with open(path) as handle:
                doc = json.load(handle)
            try:
                verdict = oracle.expected(doc["request"])
            except oracle.Unsupported:
                # The oracle models only divisions that are available (a step of one frame
                # or more); the spike's requests guarantee it. Such a fixture is skipped.
                skipped.append(os.path.basename(path))
                continue
            self.assertIsNone(verdict.refusal, path)
            self.assertEqual(oracle.compare(doc["expected"], verdict.result), [], path)
        self.assertLessEqual(len(skipped), 1, skipped)
        for name in skipped:
            self.assertIn("division-40000", name)

    def test_worked_operation_fixtures_of_0_7(self):
        # resolve, locate, offset, window, count, phase, unphase, coincidence over a map
        self.check_files("fixtures/contract-0.7/ops/worked-*.json", 17)

    def test_worked_grid_fixture_of_0_7(self):
        self.check_files("fixtures/contract-0.7/grid/worked-grid-bars-1-to-5-no-divisions.json", 1)

    def test_pulse_fixtures_of_0_8(self):
        self.check_files("fixtures/contract-0.8/ops/pulses-3-8-*.json", 1)
        self.check_files("fixtures/contract-0.8/ops/pulse-count-*.json", 1)
        self.check_files("fixtures/contract-0.8/ops/pulses-two-pulses-in-one-sample-nearest-frame.json", 1)

    def test_remainder_corner_answers_bar_4(self):
        self.check_files("fixtures/contract-0.7/ops/remainder-four-coprime-12-digit-tempos-answer-bar-4.json", 1)


def one_decimal_request(bars_summed):
    """Resolve the start of the bar after `bars_summed` one-bar segments of distinct
    one-decimal tempos 100.0, 100.1, ... (4/4, 48 kHz)."""
    texts = ["%d.%d" % divmod(1000 + k, 10) for k in range(bars_summed + 1)]
    return {
        "version": "0.8",
        "operation": "resolve",
        "tempo": tempo(texts[0]),
        "meter": meter(4, 4),
        "beatGrouping": [1, 1, 1, 1],
        "sampleRate": 48000,
        "changes": [change(b + 1, texts[b], 4, 4, [1, 1, 1, 1]) for b in range(1, bars_summed + 1)],
        "points": [{"bar": bars_summed + 1, "span": 1, "fraction": frac(0, 1)}],
    }


class RefusalModelTests(unittest.TestCase):
    def test_four_coprime_tempos_refuse_bar_5(self):
        path = os.path.join(ROOT, "fixtures/contract-0.7/raw/remainder-four-coprime-12-digit-tempos-refuse-bar-5.json")
        with open(path) as handle:
            doc = json.load(handle)
        request = json.loads(doc["input"]["text"])
        verdict = oracle.expected(request)
        self.assertEqual(verdict.refusal, "unrepresentable-value")
        self.assertGreater(verdict.maxmag, BOUND)

    def test_one_decimal_tempos_reach_is_17_answered_18_refused(self):
        # Documented and pinned in the engine tests: a start summing 17 distinct one-decimal
        # tempos answers (bar 18), the start summing 18 is refused (bar 19).
        answered = oracle.expected(one_decimal_request(17))
        refused = oracle.expected(one_decimal_request(18))
        self.assertIsNone(answered.refusal)
        self.assertLessEqual(answered.maxmag, BOUND)
        self.assertEqual(refused.refusal, "unrepresentable-value")
        self.assertGreater(refused.maxmag, BOUND)


class ComparisonAndBoundTests(unittest.TestCase):
    def sample(self):
        doc = os.path.join(ROOT, "fixtures/contract-0.7/ops/worked-resolve-bar-starts-4-and-5.json")
        with open(doc) as handle:
            return json.load(handle)

    def test_equal_documents_report_no_difference(self):
        want = self.sample()["expected"]
        self.assertEqual(oracle.compare(want, copy.deepcopy(want)), [])

    def test_one_changed_digit_is_a_mismatch_and_names_the_path(self):
        want = self.sample()["expected"]
        got = copy.deepcopy(want)
        # 388,571 3/7 -> 388,571 3/8 changes one digit of one denominator
        got["points"][1]["time"]["remainder"]["denominator"] = "8"
        diffs = oracle.compare(want, got)
        self.assertEqual(len(diffs), 1)
        self.assertIn("points[1].time.remainder.denominator", diffs[0])

    def test_a_missing_and_an_extra_field_are_mismatches(self):
        want = self.sample()["expected"]
        got = copy.deepcopy(want)
        del got["points"][0]["frames"]
        got["points"][0]["extra"] = 1
        self.assertEqual(len(oracle.compare(want, got)), 2)

    def test_max_component_and_margin(self):
        doc = {"a": {"numerator": "12", "denominator": "7"}, "b": [str(BOUND)], "bar": 3}
        self.assertEqual(oracle.max_component(doc), BOUND)
        bits, ratio = oracle.margin(BOUND)
        self.assertEqual(ratio, F(1))
        self.assertEqual(bits, 0.0)
        bits, ratio = oracle.margin(BOUND // 4)
        self.assertEqual(ratio, F(BOUND, BOUND // 4))
        self.assertAlmostEqual(bits, 2.0, places=3)


if __name__ == "__main__":
    unittest.main()
