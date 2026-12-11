"""Known-answer tests of the ramp generator (lattice, tempo strings, the four cases).

Written BEFORE gen.py exists (plan step 2), so every expected value here was derived by
hand or comes from the wire reference, never from the code under test.

Run from the repository root:
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s experiments/ramp-spike/tools -p 'test_*.py'
"""

import unittest
from fractions import Fraction as F

import gen


class LatticeTests(unittest.TestCase):
    def test_lattice_rounding_one_step(self):
        # R1 step 1 at 44.1 kHz, q = 8: T = 90 + 60/63 = 1910/21 quarter-note BPM.
        # 240 * 44100 * 8 * 21 / 1910 = 1,778,112,000 / 1910 = 930,948.69..., which
        # rounds to 930,949 (by hand: 1910 * 930,948 = 1,778,110,680, remainder 1,320 > 955).
        # So the whole note is 930,949/8 frames and the tempo actually used is
        # 240 * 44100 * 8 / 930,949 = 84,672,000 / 930,949 (coprime: 930,949 is odd and not
        # divisible by 3, 5 or 7).
        t = F(1910, 21)
        a = gen.lattice_a(44100, 8, t)
        self.assertEqual(a, 930949)
        self.assertEqual(gen.lattice_tempo(44100, 8, a), F(84672000, 930949))

    def test_lattice_exact_values_are_kept(self):
        # 48 kHz, q = 8, 90 BPM: a = 92,160,000 / 90 = 1,024,000 exactly (a whole note of
        # 128,000 frames); 150 BPM: 614,400 (76,800 frames).
        self.assertEqual(gen.lattice_a(48000, 8, F(90)), 1024000)
        self.assertEqual(gen.lattice_a(48000, 8, F(150)), 614400)
        self.assertEqual(gen.lattice_tempo(48000, 8, 1024000), F(90))

    def test_lattice_tie_rounds_half_up(self):
        # sr = 1, q = 1, T = 96: 240 / 96 = 2.5 exactly, which rounds to 3 (the later value,
        # as the contract's own rounding rule does for a half).
        self.assertEqual(gen.lattice_a(1, 1, F(96)), 3)
        self.assertEqual(gen.lattice_tempo(1, 1, 3), F(80))

    def test_ramp_targets_are_linear(self):
        ts = gen.ramp_targets(90, 150, 64)
        self.assertEqual(len(ts), 64)
        self.assertEqual(ts[0], F(90))
        self.assertEqual(ts[63], F(150))
        self.assertEqual(ts[1], F(1910, 21))  # 90 + 60/63
        down = gen.ramp_targets(150, 90, 64)
        self.assertEqual(down[1], F(150) - F(20, 21))


class TempoStringTests(unittest.TestCase):
    def test_integer_below_a_million_is_sent_as_an_integer(self):
        self.assertEqual(gen.tempo_string(F(120)), "120")
        self.assertEqual(gen.tempo_string(F(999999)), "999999")
        # 92,160,000 / 768,000 reduces to 120 before anything is written.
        self.assertEqual(gen.tempo_string(F(92160000, 768000)), "120")

    def test_integer_of_a_million_or_more_is_sent_as_a_ratio(self):
        self.assertEqual(gen.tempo_string(F(1000000)), "1000000/1")

    def test_ratio_is_reduced_first(self):
        self.assertEqual(gen.tempo_string(F(800, 6)), "400/3")
        self.assertEqual(gen.tempo_string(F(84672000, 930949)), "84672000/930949")

    def test_reduce_first_then_check_the_limits(self):
        # 10^12 / 10 written unreduced would be "1000000000000/10" (13 digits before the
        # slash, refused). Reduced first it is the integer 10^11, which is >= 10^6, so it is
        # sent as "100000000000/1": 12 digits over 1, inside the limits.
        s = gen.tempo_string(F(10**12, 10))
        self.assertEqual(s, "100000000000/1")
        self.assertIsNone(gen.tempo_limit_failure(s))

    def test_limits_are_checked_on_the_string_sent(self):
        self.assertEqual(gen.tempo_limit_failure("1234567890123/1"), "tempo-numerator-digits")
        self.assertEqual(gen.tempo_limit_failure("1/12345678"), "tempo-denominator-digits")
        self.assertEqual(gen.tempo_limit_failure("1234567"), "tempo-whole-digits")
        self.assertEqual(gen.tempo_limit_failure("1.1234567"), "tempo-decimal-digits")
        self.assertIsNone(gen.tempo_limit_failure("123456789012/1234567"))
        self.assertIsNone(gen.tempo_limit_failure("120"))
        # leading zeros count as written
        self.assertEqual(gen.tempo_limit_failure("0000000000001/3"), "tempo-numerator-digits")

    def test_every_string_parses_back_to_the_intended_tempo(self):
        for case in ("R1", "R2", "R3", "R4"):
            for rate in (44100, 48000, 96000):
                m = gen.ramp_map(case, rate, 8)
                for step in m["segments"]:
                    self.assertEqual(F(step["tempo_text"]), step["tempo"], (case, rate))
                    self.assertIsNone(gen.tempo_limit_failure(step["tempo_text"]), (case, rate))


class RampMapTests(unittest.TestCase):
    def test_r1_shape_at_48k(self):
        m = gen.ramp_map("R1", 48000, 8)
        segs = m["segments"]
        self.assertEqual(m["sample_rate"], 48000)
        self.assertEqual(m["bars"], 72)  # 64 steps, then 8 more bars at the final tempo
        self.assertEqual(len(segs), 64)  # one entry per step: top-level plus 63 changes
        self.assertEqual([s["bar"] for s in segs], list(range(1, 65)))
        self.assertEqual(segs[0]["tempo_text"], "90")
        self.assertEqual(segs[63]["tempo_text"], "150")

    def test_meters_cycle_by_step(self):
        m = gen.ramp_map("R3", 48000, 8)
        got = [(s["meter"], s["grouping"]) for s in m["segments"][:7]]
        self.assertEqual(
            got,
            [
                ((4, 4), [1, 1, 1, 1]),
                ((7, 8), [2, 2, 3]),
                ((3, 4), [1, 1, 1]),
                ((5, 8), [3, 2]),
                ((6, 8), [3, 3]),
                ((12, 8), [3, 3, 3, 3]),
                ((4, 4), [1, 1, 1, 1]),
            ],
        )

    def test_four_cases(self):
        self.assertEqual(gen.CASES, {"R1": (90, 150), "R2": (150, 90), "R3": (60, 180), "R4": (180, 60)})

    def test_wire_timeline_of_a_two_entry_map(self):
        # The worked example of the wire reference (140 4/4 [2,2], then 90 7/8 [3,2,2] from bar 3).
        m = {
            "sample_rate": 48000,
            "bars": 5,
            "segments": [
                {"bar": 1, "tempo": F(140), "tempo_text": "140", "meter": (4, 4), "grouping": [2, 2]},
                {"bar": 3, "tempo": F(90), "tempo_text": "90", "meter": (7, 8), "grouping": [3, 2, 2]},
            ],
        }
        want = {
            "tempo": {"value": "140", "note": "quarter"},
            "meter": {"numerator": 4, "denominator": 4},
            "beatGrouping": [2, 2],
            "sampleRate": 48000,
            "changes": [
                {
                    "at": {"bar": 3},
                    "tempo": {"value": "90", "note": "quarter"},
                    "meter": {"numerator": 7, "denominator": 8},
                    "beatGrouping": [3, 2, 2],
                }
            ],
        }
        self.assertEqual(gen.timeline_json(m), want)


if __name__ == "__main__":
    unittest.main()
