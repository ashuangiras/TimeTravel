"""Writes docs/schema/request-0.5.schema.json and outcome-0.5.schema.json from the 0.4 files.

Every change is one exact replacement that must match exactly once (or the stated count), so a
0.4 schema that moved under this script fails loudly. The result is parsed as JSON afterwards.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
SCHEMA = ROOT / "docs" / "schema"


def edit(text, old, new, count=1):
    found = text.count(old)
    assert found == count, f"{old[:60]!r}: found {found}, expected {count}"
    return text.replace(old, new)


def request():
    text = (SCHEMA / "request-0.4.schema.json").read_text()
    text = edit(text, '"title": "TimeTravel request, contract version 0.4"',
                '"title": "TimeTravel request, contract version 0.5"')
    text = edit(text, "One request of contract version 0.4, as the",
                "One request of contract version 0.5, as the")
    text = edit(text, "Written from the approved YAML schema of contract version 0.4 (docs/proposals/contract-0.4.md, section 2.9).",
                "The same ten operations as 0.4; from 0.5 the tempo value may also be a ratio p/q (the contract 0.5 design record, aidlc intent 261208-tier2-time-structure).")
    text = edit(text, "use grid-request-0.1.schema.json for a 0.1 request, request-0.2.schema.json for a 0.2 request and request-0.3.schema.json for a 0.3 request.",
                "use grid-request-0.1.schema.json for a 0.1 request, request-0.2.schema.json for a 0.2 request, request-0.3.schema.json for a 0.3 request and request-0.4.schema.json for a 0.4 request.")
    text = edit(text, "0.4: those five plus window, count, phase, unphase and coincidence); this schema",
                "0.4 and 0.5: those five plus window, count, phase, unphase and coincidence); this schema")
    text = edit(text, "is a version 0.4 request; this schema checks the major.minor form only.",
                "is a version 0.4 or later request; this schema checks the major.minor form only.")
    text = edit(text, "0.4 also phase, unphase, coincidence, window and count. Another string",
                "0.4 and 0.5 also phase, unphase, coincidence, window and count. Another string")
    for operation, since in (("locate", "0.3"), ("offset", "0.3")):
        text = edit(text, f"A version that defines {operation}: 0.3 or 0.4.",
                    f"A version that defines {operation}: 0.3, 0.4 or 0.5.")
    for operation in ("window", "count", "phase", "unphase", "coincidence"):
        text = edit(text, f"A version that defines {operation}: 0.4.",
                    f"A version that defines {operation}: 0.4 or 0.5.")
    text = edit(text, "with the version 0.4 in a 0.4 request", "with the request's own version", 4)
    text = edit(text, "The 0.1 grid request with the version 0.4 (or 0.3 or 0.2)",
                "The 0.1 grid request with the version 0.5 (or 0.4, 0.3 or 0.2)")
    old_value = '''          "$comment": "Wrong type: wrong-type. Not digits with an optional decimal point and digits: invalid-field, rule tempo-text. The digits are counted as supplied. A value that reads as zero: invalid-field, rule greater-than-zero.",
          "type": "string",
          "pattern": "^[0-9]+(\\\\.[0-9]+)?$",
          "x-limit": {
            "whole-digits": { "name": "tempo-whole-digits", "maximum": 6 },
            "decimal-digits": { "name": "tempo-decimal-digits", "maximum": 6 }
          },
          "x-rule": "greater-than-zero"'''
    new_value = '''          "$comment": "Wrong type: wrong-type. A text with no slash: digits with an optional decimal point and digits (otherwise invalid-field, rule tempo-text); the digits are counted as supplied; a value that reads as zero: invalid-field, rule greater-than-zero. A text with one slash is a ratio p/q at version 0.5 only: two non-empty strings of digits (otherwise invalid-field, rule tempo-ratio-text), at most 12 digits before the slash (limit-exceeded, tempo-numerator-digits) and at most 7 after it (tempo-denominator-digits), counted as written so leading zeros count; a denominator that reads as zero is invalid-field, rule tempo-ratio-denominator, and a numerator that reads as zero is greater-than-zero. At versions 0.1 to 0.4 a text with a slash is invalid-field, rule tempo-text. The ratio need not be reduced.",
          "type": "string",
          "pattern": "^([0-9]+(\\\\.[0-9]+)?|[0-9]+/[0-9]+)$",
          "x-limit": {
            "whole-digits": { "name": "tempo-whole-digits", "maximum": 6 },
            "decimal-digits": { "name": "tempo-decimal-digits", "maximum": 6 },
            "ratio-numerator-digits": { "name": "tempo-numerator-digits", "maximum": 12, "from": "0.5" },
            "ratio-denominator-digits": { "name": "tempo-denominator-digits", "maximum": 7, "from": "0.5" }
          },
          "x-rule": "greater-than-zero"'''
    text = edit(text, old_value, new_value)
    return text


def outcome():
    text = (SCHEMA / "outcome-0.4.schema.json").read_text()
    text = edit(text, '"title": "TimeTravel outcome document, contract version 0.4"',
                '"title": "TimeTravel outcome document, contract version 0.5"')
    text = edit(text, "One outcome of a contract version 0.1, 0.2, 0.3 or 0.4 request",
                "One outcome of a contract version 0.1, 0.2, 0.3, 0.4 or 0.5 request")
    text = edit(text, 'supported versions at 0.4: [\\"0.1\\", \\"0.2\\", \\"0.3\\", \\"0.4\\"]',
                'supported versions at 0.5: [\\"0.1\\", \\"0.2\\", \\"0.3\\", \\"0.4\\", \\"0.5\\"]')
    text = edit(text, '"enum": ["0.1", "0.2", "0.3", "0.4"]', '"enum": ["0.1", "0.2", "0.3", "0.4", "0.5"]')
    text = edit(text, "(0.1, 0.2, 0.3 or 0.4); before that", "(0.1, 0.2, 0.3, 0.4 or 0.5); before that")
    text = edit(text, "From 0.3 also before-origin; from 0.4 also unit-mix.",
                "From 0.3 also before-origin; from 0.4 also unit-mix; from 0.5 also tempo-ratio-text and tempo-ratio-denominator.")
    text = edit(text, "From 0.4 also cycles-per-request and coincidence-count.",
                "From 0.4 also cycles-per-request and coincidence-count; from 0.5 also tempo-numerator-digits and tempo-denominator-digits.")
    return text


for name, text in (("request-0.5.schema.json", request()), ("outcome-0.5.schema.json", outcome())):
    json.loads(text)
    path = SCHEMA / name
    assert not path.exists(), f"{path} exists"
    path.write_text(text)
    print(name, len(text))
