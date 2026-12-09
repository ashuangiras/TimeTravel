"""Independent derivation of where a one-decimal tempo map stops being representable (B4 revision).

Map: 4/4 at 48 kHz, one bar per segment, tempo of bar k (counting from 0) = (1000 + k) / 10 quarter-note BPM
(100.0, 100.1, 100.2, ...). A bar of 4 quarters lasts 4 x 60 x 48000 / tempo = 115,200,000 / (1000 + k) frames.
The start of bar b is the exact sum of the first b - 1 bar lengths. A resolve point at (bar b, span 1, fraction 0)
must output the whole frame, the remainder and the elapsed seconds, each as a reduced fraction whose numerator and
denominator fit 2^127 - 1.
Standard library only.
"""
from fractions import Fraction

BOUND = 2**127 - 1
SAMPLE_RATE = 48000


def start_of_bar(bar):
    total = Fraction(0)
    for k in range(bar - 1):
        total += Fraction(115_200_000, 1000 + k)
    return total


def components(bar):
    t = start_of_bar(bar)
    frame = t.numerator // t.denominator
    remainder = t - frame
    seconds = t / SAMPLE_RATE
    return t, frame, remainder, seconds


def fits(bar):
    _, frame, remainder, seconds = components(bar)
    values = [abs(frame), remainder.numerator, remainder.denominator, seconds.numerator, seconds.denominator]
    return all(v <= BOUND for v in values)


first_refused = next(bar for bar in range(1, 400) if not fits(bar))
print("first refused bar:", first_refused)
for bar in (first_refused - 1, first_refused):
    t, frame, remainder, seconds = components(bar)
    print(bar, "frame", frame, "remainder", f"{remainder.numerator}/{remainder.denominator}",
          "seconds", f"{seconds.numerator}/{seconds.denominator}")
