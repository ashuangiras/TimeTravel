"""Writes docs/schema/request-0.6.schema.json and outcome-0.6.schema.json from the 0.5 files.

Every change is one exact replacement that must match exactly once (or the stated count), so a
0.5 schema that moved under this script fails loudly. The result is parsed as JSON afterwards.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
SCHEMA = ROOT / "docs" / "schema"


def edit(text, old, new, count=1):
    found = text.count(old)
    assert found == count, f"{old[:70]!r}: found {found}, expected {count}"
    return text.replace(old, new)


SIGNED_FRAME = ("0.6: may be negative (canonical signed text, rule decimal-text for another spelling). "
                "At 0.2 to 0.5 the unsigned spelling ^(0|[1-9][0-9]*)$ applies and a sign is decimal-text.")


def request():
    text = (SCHEMA / "request-0.5.schema.json").read_text()
    text = edit(text, '"title": "TimeTravel request, contract version 0.5"',
                '"title": "TimeTravel request, contract version 0.6"')
    text = edit(text, "One request of contract version 0.5, as the",
                "One request of contract version 0.6, as the")
    text = edit(text, "The same ten operations as 0.4; from 0.5 the tempo value may also be a ratio p/q (the contract 0.5 design record, aidlc intent 261208-tier2-time-structure).",
                "The same ten operations and tempo forms as 0.5; from 0.6 positions may lie before bar 1, beat 1 (frame 0): a bar may be 0 or negative down to -999 (at most 1,000 bars before bar 1, limit pre-roll-bars), and a frame, a window bound and the numerator of seconds may carry a leading minus sign (the contract 0.6 proposal, aidlc intent 261208-pre-roll-signed-0-6).")
    text = edit(text, "0.4 and 0.5: those five plus window, count, phase, unphase and coincidence); this schema",
                "0.4, 0.5 and 0.6: those five plus window, count, phase, unphase and coincidence); this schema")
    text = edit(text, "and request-0.4.schema.json for a 0.4 request.",
                "request-0.4.schema.json for a 0.4 request and request-0.5.schema.json for a 0.5 request. This is the 0.6 schema: it lets a bar, a startBar, a frame, a window bound and the numerator of seconds be negative, which a request that names 0.1 to 0.5 refuses (a bar below 1: invalid-field, rule positive-whole-number; a signed frame, window bound or numerator: invalid-field, rule decimal-text; from 0.3 a derived target before bar 1: before-origin).")
    text = edit(text, "0.4 and 0.5 also phase, unphase, coincidence, window and count. Another string",
                "0.4, 0.5 and 0.6 also phase, unphase, coincidence, window and count. Another string")
    text = edit(text, "A text with one slash is a ratio p/q at version 0.5 only:",
                "A text with one slash is a ratio p/q at versions 0.5 and 0.6:")

    text = edit(text, "Frame addresses and fraction components. Any other spelling is invalid-field, rule decimal-text. Magnitude at most 2^127 - 1; above it: unrepresentable-value.",
                "Fraction components, denominators, remainders and cycle lengths, unsigned at every version; a frame, a window bound or a seconds numerator in a request is this unsigned spelling at 0.2 to 0.5 and signed from 0.6 (SignedDecimalString). Any other spelling is invalid-field, rule decimal-text. Magnitude at most 2^127 - 1; above it: unrepresentable-value.")
    text = edit(text, "0.3: the numerator of a signed fraction. 0.4: the cycle index of an unphase item. \\\"-0\\\", \\\"+1\\\" and \\\"01\\\": invalid-field, rule decimal-text.",
                "0.3: the numerator of a signed fraction. 0.4: the cycle index of an unphase item. 0.6: a frame, a window bound (firstFrame, endFrameExclusive) and the numerator of seconds; at 0.2 to 0.5 a sign there is refused. \\\"-0\\\", \\\"+1\\\" and \\\"01\\\": invalid-field, rule decimal-text.")

    text = edit(text, '''        "frame": {
          "$comment": "A whole frame at the request's sampleRate.",
          "$ref": "#/definitions/DecimalString"
        },''', f'''        "frame": {{
          "$comment": "A whole frame at the request's sampleRate. {SIGNED_FRAME} A frame names no bar, so it is judged against 2^127 - 1 only (unrepresentable-value), never against pre-roll-bars.",
          "$ref": "#/definitions/SignedDecimalString"
        }},''')

    text = edit(text, "There is no signed time: a sign in frame is decimal-text.\"",
                "0.6: a time before bar 1 is written with a minus sign in frame or in the numerator of seconds (at 0.3 to 0.5 a sign there is decimal-text). A located time below the start of bar -999: limit-exceeded, limit pre-roll-bars, at times[i].\"")
    text = edit(text, '''"$comment": "A whole frame at the request's sampleRate, 0 or more.",
          "$ref": "#/definitions/DecimalString"''',
                f'''"$comment": "A whole frame at the request's sampleRate. {SIGNED_FRAME}",
          "$ref": "#/definitions/SignedDecimalString"''', 2)
    text = edit(text, '''"$comment": "seconds x sampleRate frames, exactly; at least 0, in any terms.",
          "$ref": "#/definitions/FractionInput"''',
                '''"$comment": "seconds x sampleRate frames, exactly, in any terms. 0.6: the numerator may be negative (rule decimal-text for another spelling); at 0.3 to 0.5 seconds is at least 0 and a sign is decimal-text.",
          "$ref": "#/definitions/SignedFractionInput"''', 2)
    text = edit(text, "An instant is never negative: a sign in frame is decimal-text. A bar above 1,010,000: limit-exceeded, limit bar-number, at the instant's path.",
                "At 0.4 and 0.5 an instant is never negative: a sign in frame or in the numerator of seconds is decimal-text; from 0.6 it may be negative. A bar above 1,010,000: limit-exceeded, limit bar-number, at the instant's path. From 0.6 an instant below the start of bar -999: limit-exceeded, limit pre-roll-bars, at the instant's path (a coordinate's own bar at its bar path).")

    text = edit(text, "0.4: the half-open range of whole frames [firstFrame, endFrameExclusive). The end must be at or after the first",
                "0.4: the half-open range of whole frames [firstFrame, endFrameExclusive); 0.6: either bound may be negative (at 0.4 and 0.5 a sign is decimal-text). The end must be at or after the first")
    text = edit(text, "limit-exceeded, limit bar-number, at window.endFrameExclusive.\",\n      \"type\": \"object\",",
                "limit-exceeded, limit bar-number, at window.endFrameExclusive. From 0.6 a first frame below the lowest start (floor(-1000 x B) for assign time, floor(-1000 x B + 1/2) for assign nearest-frame, B the bar length in frames): limit-exceeded, limit pre-roll-bars, at window.firstFrame; the order of the checks is the end before the first frame, then the lowest start, then the highest end.\",\n      \"type\": \"object\",")
    text = edit(text, '''        "firstFrame": { "$ref": "#/definitions/DecimalString" },
        "endFrameExclusive": { "$ref": "#/definitions/DecimalString" }''',
                '''        "firstFrame": { "$ref": "#/definitions/SignedDecimalString" },
        "endFrameExclusive": { "$ref": "#/definitions/SignedDecimalString" }''')

    text = edit(text, "The 0.1 grid request with the version 0.5 (or 0.4, 0.3 or 0.2)",
                "The 0.1 grid request with the version 0.6 (or 0.5, 0.4, 0.3 or 0.2)")
    text = edit(text, '''        "startBar": {
          "type": "integer",
          "minimum": 1,
          "x-limit": { "name": "start-bar", "maximum": 1000000 }
        },''', '''        "startBar": {
          "$comment": "0.6: -999 to 1,000,000 (0 and the negative bars lie before bar 1; a start bar below -999: limit-exceeded, limit pre-roll-bars; above 1,000,000: limit-exceeded, limit start-bar). At 0.1 to 0.5 a start bar below 1 is invalid-field, rule positive-whole-number.",
          "type": "integer",
          "minimum": -999,
          "x-limit": {
            "start-bar": { "name": "start-bar", "maximum": 1000000 },
            "pre-roll-bars": { "name": "pre-roll-bars", "minimum": -999, "from": "0.6" }
          }
        },''')
    text = edit(text, '''        "bar": {
          "$comment": "Below 1: invalid-field, rule positive-whole-number.",
          "type": "integer",
          "minimum": 1,
          "x-limit": { "name": "bar-number", "maximum": 1010000 }
        },''', '''        "bar": {
          "$comment": "0.6: -999 to 1,010,000; bar 1 is frame 0, bar 0 is the bar before it (a bar below -999: limit-exceeded, limit pre-roll-bars, at the bar's own path; above 1,010,000: limit-exceeded, limit bar-number). At 0.2 to 0.5 a bar below 1 is invalid-field, rule positive-whole-number.",
          "type": "integer",
          "minimum": -999,
          "x-limit": {
            "bar-number": { "name": "bar-number", "maximum": 1010000 },
            "pre-roll-bars": { "name": "pre-roll-bars", "minimum": -999, "from": "0.6" }
          }
        },''')

    text = edit(text, "A version that defines locate: 0.3, 0.4 or 0.5.", "A version that defines locate: 0.3, 0.4, 0.5 or 0.6.")
    text = edit(text, "A version that defines offset: 0.3, 0.4 or 0.5.", "A version that defines offset: 0.3, 0.4, 0.5 or 0.6.")
    for operation in ("window", "count", "phase", "unphase", "coincidence"):
        text = edit(text, f"A version that defines {operation}: 0.4 or 0.5.",
                    f"A version that defines {operation}: 0.4, 0.5 or 0.6.")
    text = edit(text, "a negative index is allowed whenever the position is within the timeline (otherwise before-origin, at items[i].cycle).",
                "a negative index is allowed whenever the position is within the timeline: at 0.4 and 0.5 at or after the origin (otherwise before-origin, at items[i].cycle); from 0.6 at or after the start of bar -999 (otherwise limit-exceeded, limit pre-roll-bars, at items[i].cycle).")
    return text


def outcome():
    text = (SCHEMA / "outcome-0.5.schema.json").read_text()
    text = edit(text, '"title": "TimeTravel outcome document, contract version 0.5"',
                '"title": "TimeTravel outcome document, contract version 0.6"')
    text = edit(text, "One outcome of a contract version 0.1, 0.2, 0.3, 0.4 or 0.5 request",
                "One outcome of a contract version 0.1, 0.2, 0.3, 0.4, 0.5 or 0.6 request")
    text = edit(text, "Written from the approved YAML schema of contract version 0.4 (docs/proposals/contract-0.4.md, section 2.9).",
                "Written from the approved YAML schema of contract version 0.4 (docs/proposals/contract-0.4.md, section 2.9). From 0.6 a position may lie before bar 1: a bar may be 0 or negative, and a frame, a frames entry, a nearestFrame, a range or window bound and the numerator of elapsedSeconds may carry a leading minus sign.")
    text = edit(text, "only the numerator of a SignedFraction (the residual of a quantized time) and the cycle index of a phase point may start with a minus sign.",
                "only the numerator of a SignedFraction (the residual of a quantized time; from 0.6 also elapsedSeconds), the cycle index of a phase point and, from 0.6, a frame, a frames entry, a nearestFrame and the bounds of a range or window may start with a minus sign (a frameCount never does).")
    text = edit(text, 'supported versions at 0.5: [\\"0.1\\", \\"0.2\\", \\"0.3\\", \\"0.4\\", \\"0.5\\"]',
                'supported versions at 0.6: [\\"0.1\\", \\"0.2\\", \\"0.3\\", \\"0.4\\", \\"0.5\\", \\"0.6\\"]')
    text = edit(text, '"enum": ["0.1", "0.2", "0.3", "0.4", "0.5"]', '"enum": ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6"]')
    text = edit(text, "(0.1, 0.2, 0.3, 0.4 or 0.5); before that", "(0.1, 0.2, 0.3, 0.4, 0.5 or 0.6); before that")

    text = edit(text, "Frame addresses, frame counts, counts, fraction components. Magnitude at most 2^127 - 1 (a count is never near it).",
                "Frame counts, counts, denominators and the components of an unsigned Fraction, never negative. A frame address is a SignedDecimalString from 0.6 (it is this unsigned spelling at 0.1 to 0.5, where it is never negative). Magnitude at most 2^127 - 1 (a count is never near it).")
    text = edit(text, "0.3: the numerator of a SignedFraction. 0.4: the cycle index of a phase point. Never -0.",
                "0.3: the numerator of a SignedFraction. 0.4: the cycle index of a phase point. 0.6: a frame (FramePosition.frame, a frames entry, nearestFrame), the bounds of a range or window. A negative frame is the floor of a time that lies before frame 0, with the remainder at least 0 (frame -3429 with remainder 3/7 is -3428 4/7). Never -0.")
    text = edit(text, '''        "frame": { "$ref": "#/definitions/DecimalString" },
        "remainder": {''', '''        "frame": { "$ref": "#/definitions/SignedDecimalString" },
        "remainder": {''')
    text = edit(text, '''"$comment": "Present only when frameRounding was requested.",
              "$ref": "#/definitions/DecimalString"''', '''"$comment": "Present only when frameRounding was requested. From 0.6 it may be negative; an exact half goes to the later frame (-1/2 is 0, -3/2 is -1).",
              "$ref": "#/definitions/SignedDecimalString"''')
    text = edit(text, '''      "items": { "$ref": "#/definitions/DecimalString" }
    },
    "Position": {''', '''      "items": { "$ref": "#/definitions/SignedDecimalString" }
    },
    "Position": {''')
    text = edit(text, '''"$comment": "Exact: (frame + remainder) / sampleRate.",
          "$ref": "#/definitions/Fraction"''', '''"$comment": "Exact: (frame + remainder) / sampleRate. From 0.6 the numerator is negative before bar 1, beat 1.",
          "$ref": "#/definitions/SignedFraction"''')
    text = edit(text, '''"$comment": "Present only when frameRounding was requested (in a window result also when assign was nearest-frame).",
          "$ref": "#/definitions/DecimalString"''', '''"$comment": "Present only when frameRounding was requested (in a window result also when assign was nearest-frame). From 0.6 it may be negative.",
          "$ref": "#/definitions/SignedDecimalString"''')
    text = edit(text, '''"$comment": "Exact: the point's time / sampleRate.",
                "$ref": "#/definitions/Fraction"''', '''"$comment": "Exact: the point's time / sampleRate. From 0.6 the numerator may be negative.",
                "$ref": "#/definitions/SignedFraction"''')
    text = edit(text, '''"$comment": "Present only when frameRounding was requested.",
                      "$ref": "#/definitions/DecimalString"''', '''"$comment": "Present only when frameRounding was requested. From 0.6 it may be negative.",
                      "$ref": "#/definitions/SignedDecimalString"''')
    text = edit(text, '''        "bar": { "type": "integer", "minimum": 1 },''',
                '''        "bar": {
          "$comment": "From 0.6 a bar may be 0 or negative, down to -999; at 0.1 to 0.5 it is 1 or more. Bar 1, beat 1 is frame 0.",
          "type": "integer"
        },''')
    text = edit(text, '''        "firstFrame": { "$ref": "#/definitions/DecimalString" },
        "endFrameExclusive": { "$ref": "#/definitions/DecimalString" },
        "frameCount": {''', '''        "firstFrame": { "$ref": "#/definitions/SignedDecimalString" },
        "endFrameExclusive": { "$ref": "#/definitions/SignedDecimalString" },
        "frameCount": {''')
    text = edit(text, '''            "firstFrame": { "$ref": "#/definitions/DecimalString" },
            "endFrameExclusive": { "$ref": "#/definitions/DecimalString" },''', '''            "firstFrame": { "$ref": "#/definitions/SignedDecimalString" },
            "endFrameExclusive": { "$ref": "#/definitions/SignedDecimalString" },''')
    text = edit(text, '"startBar": { "type": "integer" },',
                '"startBar": { "$comment": "From 0.6 it may be 0 or negative, down to -999.", "type": "integer" },')

    text = edit(text, "From 0.3 also before-origin; from 0.4 also unit-mix; from 0.5 also tempo-ratio-text and tempo-ratio-denominator.",
                "From 0.3 also before-origin (at 0.3 to 0.5 only; it is never raised at 0.6); from 0.4 also unit-mix; from 0.5 also tempo-ratio-text and tempo-ratio-denominator. The rule decimal-text, at 0.6, also covers a signed frame or numerator written with -0, +, or a leading zero.")
    text = edit(text, "From 0.4 also cycles-per-request and coincidence-count; from 0.5 also tempo-numerator-digits and tempo-denominator-digits.",
                "From 0.4 also cycles-per-request and coincidence-count; from 0.5 also tempo-numerator-digits and tempo-denominator-digits; from 0.6 also pre-roll-bars (value 1000).")
    return text


for name, text in (("request-0.6.schema.json", request()), ("outcome-0.6.schema.json", outcome())):
    json.loads(text)
    path = SCHEMA / name
    assert not path.exists(), f"{path} exists"
    path.write_text(text)
    print(name, len(text))
