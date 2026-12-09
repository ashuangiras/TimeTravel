"""Writes docs/schema/request-0.7.schema.json and outcome-0.7.schema.json from the 0.6 files.

Every change is one exact replacement that must match exactly once (or the stated count), so a
0.6 schema that moved under this script fails loudly. The result is parsed as JSON afterwards.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
SCHEMA = ROOT / "docs" / "schema"


def edit(text, old, new, count=1):
    found = text.count(old)
    assert found == count, f"{old[:70]!r}: found {found}, expected {count}"
    return text.replace(old, new)


CHANGES_DEFINITIONS = '''    "Changes": {
      "$comment": "0.7: timeline changes, a member of every operation (optional; absent and [] mean one segment). Each entry is a complete definition that takes effect at the start of a bar of 2 or more and holds until the next entry; the request's own tempo, meter and beatGrouping hold from the start of time, through every pre-roll bar and bar 1, up to the first change. At most 256 entries, counted as supplied before any entry is read (limit-exceeded, limit changes-per-request, at changes; the schema's maxItems says 256, but a breach of it is limit-exceeded in TimeTravel). Not an array: invalid-field, rule wrong-type. At 0.1 to 0.6 changes is an unknown field: invalid-field, rule unknown-field, at changes. The sampleRate is the request's one; an entry that names sampleRate is an unknown field at changes[i].sampleRate.",
      "type": "array",
      "maxItems": 256,
      "x-limit": { "name": "changes-per-request", "maximum": 256 },
      "items": { "$ref": "#/definitions/TimelineChange" }
    },
    "TimelineChange": {
      "$comment": "0.7: one change. All four members are required (a complete definition, no inheritance); no others. The entries are checked in order, and inside an entry the members in the order at, tempo, meter, beatGrouping, each with the rules and limits of the top-level member of that name, reported at changes[i].tempo.value and so on. An entry identical to the one before it is accepted (a no-op).",
      "type": "object",
      "additionalProperties": false,
      "required": ["at", "tempo", "meter", "beatGrouping"],
      "properties": {
        "at": { "$ref": "#/definitions/ChangeAt" },
        "tempo": { "$ref": "#/definitions/Tempo" },
        "meter": { "$ref": "#/definitions/Meter" },
        "beatGrouping": {
          "$comment": "The entries add up to this entry's own meter.numerator (grouping-sum at changes[i].beatGrouping otherwise).",
          "$ref": "#/definitions/BeatGrouping"
        }
      }
    },
    "ChangeAt": {
      "$comment": "0.7: where an entry starts: the start of bar `bar`. An object so that a later version can add span and fraction.",
      "type": "object",
      "additionalProperties": false,
      "required": ["bar"],
      "properties": {
        "bar": {
          "$comment": "A whole number from 2 to 1,010,000, greater than the previous entry's. Below 2 (bar 1, 0 or negative): invalid-field, rule allowed-range; not greater than the previous entry's bar: invalid-field, rule change-order; above 1,010,000: limit-exceeded, limit bar-number; written with a decimal point: whole-number; not a number: wrong-type. All at changes[i].at.bar. A change at bar 1,010,000 is accepted and defines the last bar.",
          "type": "integer",
          "minimum": 2,
          "x-limit": { "name": "bar-number", "maximum": 1010000 }
        }
      }
    },
'''

RESULT_UNAVAILABLE_COMMENT = (
    "One entry per division and beat-group number; without changes it applies to that group in every bar of the range "
    "(at most 2,048 entries). In a window or count result only the spans the window touches are listed. "
    "0.7, a request that has at least one change: an entry is one run of consecutive bars, firstBar to lastBar "
    "inclusive, taken from the bars the operation reports (grid: every bar of the range; resolve, offset, unphase, "
    "locate and coincidence: the bars of the answered points; window and count: the bars the interval touches, "
    "and only the spans it touches), in which that division is unavailable in that span with that framesPerStep. "
    "A bar that is not a reported bar never belongs to a run. Entries are ordered by division, then span, then "
    "firstBar. At most 10,000 entries (limit-exceeded, limit unavailable-entries, no field)."
)


def request():
    text = (SCHEMA / "request-0.6.schema.json").read_text()
    text = edit(text, '"title": "TimeTravel request, contract version 0.6"',
                '"title": "TimeTravel request, contract version 0.7"')
    text = edit(text, "One request of contract version 0.6, as the",
                "One request of contract version 0.7, as the")
    text = edit(text, "(the contract 0.6 proposal, aidlc intent 261208-pre-roll-signed-0-6).",
                "(the contract 0.6 proposal, aidlc intent 261208-pre-roll-signed-0-6). From 0.7 every operation may carry changes, a list of at most 256 complete tempo, meter and beat-grouping definitions that take effect at the start of a bar of 2 or more (a tempo and meter map; the contract 0.7 proposal, aidlc intent 261209-tempo-meter-maps).")
    text = edit(text, "0.4, 0.5 and 0.6: those five plus window, count, phase, unphase and coincidence); this schema",
                "0.4 to 0.7: those five plus window, count, phase, unphase and coincidence); this schema")
    text = edit(text, "This is the 0.6 schema: it lets a bar",
                "request-0.6.schema.json for a 0.6 request. This is the 0.7 schema: it adds the optional changes member (Changes), which a request that names 0.1 to 0.6 refuses (invalid-field, rule unknown-field, at changes), and keeps the 0.6 position rules: it lets a bar")
    text = edit(text, "0.4, 0.5 and 0.6 also phase, unphase, coincidence, window and count. Another string",
                "0.4 to 0.7 also phase, unphase, coincidence, window and count. Another string")
    text = edit(text, "A text with one slash is a ratio p/q at versions 0.5 and 0.6:",
                "A text with one slash is a ratio p/q at versions 0.5 to 0.7:")

    text = edit(text, "    \"Divisions\": {\n", CHANGES_DEFINITIONS + "    \"Divisions\": {\n")
    text = edit(text, '        "sampleRate": { "$ref": "#/definitions/SampleRate" },\n',
                '        "sampleRate": { "$ref": "#/definitions/SampleRate" },\n'
                '        "changes": { "$ref": "#/definitions/Changes" },\n', 9)
    text = edit(text, '''        "sampleRate": {
          "$comment": "Also the rate of every frame-position point.",
          "$ref": "#/definitions/SampleRate"
        },
''', '''        "sampleRate": {
          "$comment": "Also the rate of every frame-position point.",
          "$ref": "#/definitions/SampleRate"
        },
        "changes": { "$ref": "#/definitions/Changes" },
''')

    text = edit(text, "The 0.1 grid request with the version 0.6 (or 0.5, 0.4, 0.3 or 0.2)",
                "The 0.1 grid request with the version 0.7 (or 0.6, 0.5, 0.4, 0.3 or 0.2)")
    text = edit(text, "above the number of beatGrouping entries: invalid-field, rule allowed-range.",
                "above the number of beatGrouping entries: invalid-field, rule allowed-range (0.7, a request with changes: the entries of the definition in force in the coordinate's bar, so the limit can differ from bar to bar).")
    text = edit(text, "A version that defines locate: 0.3, 0.4, 0.5 or 0.6.", "A version that defines locate: 0.3 to 0.7.")
    text = edit(text, "A version that defines offset: 0.3, 0.4, 0.5 or 0.6.", "A version that defines offset: 0.3 to 0.7.")
    for operation in ("window", "count", "phase", "unphase", "coincidence"):
        text = edit(text, f"A version that defines {operation}: 0.4, 0.5 or 0.6.",
                    f"A version that defines {operation}: 0.4 to 0.7.")
    return text


def outcome():
    text = (SCHEMA / "outcome-0.6.schema.json").read_text()
    text = edit(text, '"title": "TimeTravel outcome document, contract version 0.6"',
                '"title": "TimeTravel outcome document, contract version 0.7"')
    text = edit(text, "One outcome of a contract version 0.1, 0.2, 0.3, 0.4, 0.5 or 0.6 request",
                "One outcome of a contract version 0.1, 0.2, 0.3, 0.4, 0.5, 0.6 or 0.7 request")
    text = edit(text, "the numerator of elapsedSeconds may carry a leading minus sign.",
                "the numerator of elapsedSeconds may carry a leading minus sign. From 0.7, in an answer to a request that has changes, an unavailableSpans entry may carry firstBar and lastBar (a run of bars), the list may hold up to 10,000 entries, and a coincidence-result may carry periodBars or periodWholeNotes.")
    text = edit(text, 'supported versions at 0.6: [\\"0.1\\", \\"0.2\\", \\"0.3\\", \\"0.4\\", \\"0.5\\", \\"0.6\\"]',
                'supported versions at 0.7: [\\"0.1\\", \\"0.2\\", \\"0.3\\", \\"0.4\\", \\"0.5\\", \\"0.6\\", \\"0.7\\"]')
    text = edit(text, '"enum": ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6"]',
                '"enum": ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7"]')
    text = edit(text, "(0.1, 0.2, 0.3, 0.4, 0.5 or 0.6); before that", "(0.1, 0.2, 0.3, 0.4, 0.5, 0.6 or 0.7); before that")

    text = edit(text, '''      "$comment": "One entry per division and beat-group number; it applies to that group in every bar of the range. In a window or count result only the spans the window touches are listed.",
      "type": "object",
      "required": ["division", "span", "reason", "framesPerStep"],
      "properties": {
        "division": { "type": "integer" },
        "span": {
          "$comment": "Beat-group number within a bar.",
          "type": "integer"
        },
''', f'''      "$comment": "{RESULT_UNAVAILABLE_COMMENT}",
      "type": "object",
      "required": ["division", "span", "reason", "framesPerStep"],
      "properties": {{
        "division": {{ "type": "integer" }},
        "span": {{
          "$comment": "Beat-group number within a bar.",
          "type": "integer"
        }},
        "firstBar": {{
          "$comment": "0.7, present only in an answer to a request that has changes (always together with lastBar): the first bar of the run.",
          "type": "integer"
        }},
        "lastBar": {{
          "$comment": "0.7, present only with firstBar: the last bar of the run, inclusive.",
          "type": "integer"
        }},
''')
    text = edit(text, '          "maxItems": 2048,\n          "items": { "$ref": "#/definitions/UnavailableSpan" }',
                '          "maxItems": 10000,\n          "items": { "$ref": "#/definitions/UnavailableSpan" }', 8)

    text = edit(text, '''        "periodSpans": {
          "$comment": "The period in beat spans, present when every cycle is in spans.",
          "$ref": "#/definitions/Fraction"
        },
''', '''        "periodSpans": {
          "$comment": "The period in beat spans, present when every cycle is in spans.",
          "$ref": "#/definitions/Fraction"
        },
        "periodBars": {
          "$comment": "0.7: the period in bars (a bar is one unit whatever its length), present only when the request has changes and every cycle is in bars.",
          "$ref": "#/definitions/Fraction"
        },
        "periodWholeNotes": {
          "$comment": "0.7: the period in whole notes, present only when the request has changes and every cycle is in whole-notes.",
          "$ref": "#/definitions/Fraction"
        },
''')
    text = edit(text, "Absence does not mean the coincidences are irregular.\",",
                "Absence does not mean the coincidences are irregular. 0.7, a request that has changes: only when every cycle is in frames or seconds (one elapsed class); a spans, bars or whole-notes class is reported in its own member.\",")
    text = edit(text, "Absence does not mean the cycle is irregular. loopFrames",
                "Absence does not mean the cycle is irregular. 0.7, a request that has changes: present only for a cycle in frames or seconds, because a cycle in bars, whole-notes or spans has no constant length in frames. loopFrames")

    text = edit(text, "The rule decimal-text, at 0.6, also covers a signed frame or numerator written with -0, +, or a leading zero.",
                "The rule decimal-text, at 0.6, also covers a signed frame or numerator written with -0, +, or a leading zero. From 0.7 also change-order (the bar of a changes entry, at changes[i].at.bar, is not greater than the previous entry's); unknown-field also names changes at 0.1 to 0.6 and the members of an entry at changes[i]; unit-mix also covers a coincidence request that has changes and names cycles of more than one class (elapsed: frames and seconds together, whole-notes, bars, spans).")
    text = edit(text, "from 0.6 also pre-roll-bars (value 1000).",
                "from 0.6 also pre-roll-bars (value 1000); from 0.7 also changes-per-request (value 256, field changes) and unavailable-entries (value 10000, no field, with a suggestion); bar-number also bounds changes[i].at.bar.")
    return text


for name, text in (("request-0.7.schema.json", request()), ("outcome-0.7.schema.json", outcome())):
    json.loads(text)
    path = SCHEMA / name
    assert not path.exists(), f"{path} exists"
    path.write_text(text)
    print(name, len(text))
