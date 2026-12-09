"""ONE-OFF conformance check of docs/schema/request-0.7.schema.json and outcome-0.7.schema.json.

Standard library only; no JSON Schema validator is installed and none was added. The mini-checker below
supports exactly the draft-07 keywords the two files use (it fails loudly on any other validating keyword):
$ref, type, required, properties, additionalProperties, items, minItems, maxItems, minimum, maximum, pattern,
enum, const, oneOf, allOf (anyOf and not are implemented too). It is not a full implementation and does not
check the files against the draft-07 meta-schema. It writes nothing. Nothing runs it: it is not part of
scripts/check.sh and no committed test checks the schemas.

Run from anywhere: PYTHONDONTWRITEBYTECODE=1 python3 check-schemas-0-7.py
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
SCHEMA = ROOT / "docs" / "schema"
REQUEST = json.loads((SCHEMA / "request-0.7.schema.json").read_text())
OUTCOME = json.loads((SCHEMA / "outcome-0.7.schema.json").read_text())

VALIDATING = {"$ref", "type", "required", "properties", "additionalProperties", "items", "minItems", "maxItems",
              "minimum", "maximum", "pattern", "enum", "const", "oneOf", "allOf", "anyOf", "not"}
ANNOTATIONS = {"$schema", "$comment", "title", "description", "default", "definitions", "x-rule", "x-limit"}


def keywords(node, found):
    if isinstance(node, dict):
        for key, value in node.items():
            found.add(key)
            if key in ("x-limit", "x-rule", "const", "enum", "default"):
                continue
            if key in ("properties", "definitions"):
                for child in value.values():
                    keywords(child, found)
            else:
                keywords(value, found)
    elif isinstance(node, list):
        for child in node:
            keywords(child, found)


def check_keywords(schema, name):
    found = set()
    keywords(schema, found)
    unknown = found - VALIDATING - ANNOTATIONS - {"properties"}
    assert not unknown, (name, unknown)


def resolve(schema, root):
    while "$ref" in schema:
        ref = schema["$ref"]
        assert ref.startswith("#/definitions/"), ref
        schema = root["definitions"][ref[len("#/definitions/"):]]
    return schema


def is_type(kind, value):
    if kind == "integer":
        return isinstance(value, int) and not isinstance(value, bool)
    if kind == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool)
    return {"string": isinstance(value, str), "boolean": isinstance(value, bool),
            "array": isinstance(value, list), "object": isinstance(value, dict),
            "null": value is None}[kind]


def validate(schema, value, root, path, errors):
    count = len(errors)
    if "$ref" in schema:
        validate(resolve(schema, root), value, root, path, errors)
        siblings = {k: v for k, v in schema.items() if k not in ("$ref", "$comment")}
        if not siblings:
            return
        schema = siblings
    if "type" in schema and not is_type(schema["type"], value):
        errors.append(f"{path}: not a {schema['type']}")
        return
    if "const" in schema and value != schema["const"]:
        errors.append(f"{path}: not {schema['const']!r}")
    if "enum" in schema and value not in schema["enum"]:
        errors.append(f"{path}: {value!r} not in {schema['enum']}")
    if "pattern" in schema and isinstance(value, str) and not re.search(schema["pattern"], value):
        errors.append(f"{path}: {value!r} does not match {schema['pattern']}")
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        if "minimum" in schema and value < schema["minimum"]:
            errors.append(f"{path}: {value} below {schema['minimum']}")
        if "maximum" in schema and value > schema["maximum"]:
            errors.append(f"{path}: {value} above {schema['maximum']}")
    if isinstance(value, list):
        if "minItems" in schema and len(value) < schema["minItems"]:
            errors.append(f"{path}: {len(value)} items, minimum {schema['minItems']}")
        if "maxItems" in schema and len(value) > schema["maxItems"]:
            errors.append(f"{path}: {len(value)} items, maximum {schema['maxItems']}")
        if "items" in schema:
            for index, item in enumerate(value):
                validate(schema["items"], item, root, f"{path}[{index}]", errors)
    if isinstance(value, dict):
        for name in schema.get("required", []):
            if name not in value:
                errors.append(f"{path}: missing {name}")
        properties = schema.get("properties", {})
        for name, item in value.items():
            if name in properties:
                validate(properties[name], item, root, f"{path}.{name}", errors)
            elif schema.get("additionalProperties") is False:
                errors.append(f"{path}: unknown member {name}")
    for sub in schema.get("allOf", []):
        validate(sub, value, root, path, errors)
    if "anyOf" in schema:
        if not any(not branch_errors(sub, value, root, path) for sub in schema["anyOf"]):
            errors.append(f"{path}: matches none of anyOf")
    if "not" in schema and not branch_errors(schema["not"], value, root, path):
        errors.append(f"{path}: matches a not schema")
    if "oneOf" in schema:
        matching = sum(1 for sub in schema["oneOf"] if not branch_errors(sub, value, root, path))
        if matching != 1:
            errors.append(f"{path}: matches {matching} branches of oneOf")
    return len(errors) == count


def branch_errors(schema, value, root, path):
    errors = []
    validate(schema, value, root, path, errors)
    return errors


def refs_resolve(node, root):
    if isinstance(node, dict):
        if "$ref" in node:
            resolve({"$ref": node["$ref"]}, root)
        for child in node.values():
            refs_resolve(child, root)
    elif isinstance(node, list):
        for child in node:
            refs_resolve(child, root)


def request_ok(document):
    return not branch_errors(REQUEST, document, REQUEST, "$")


def outcome_ok(document):
    return not branch_errors(OUTCOME, document, OUTCOME, "$")


def at_0_7(document):
    """A copy of a 0.6 request or expected document with its own version member set to 0.7."""
    copy = json.loads(json.dumps(document))
    assert copy["version"] == "0.6"
    copy["version"] = "0.7"
    return copy


failures = []
report = []


def expect(label, condition, detail=""):
    if not condition:
        failures.append(f"{label} {detail}".strip())


# 1. both files are JSON, use only the supported keywords, every $ref resolves
for name, schema in (("request-0.7", REQUEST), ("outcome-0.7", OUTCOME)):
    check_keywords(schema, name)
    refs_resolve(schema, schema)
report.append(f"both files are JSON; keywords supported by the checker only; every $ref resolves "
              f"({len(REQUEST['definitions'])} definitions in the request file, {len(OUTCOME['definitions'])} in the outcome file)")

# 2. the fixtures of contract 0.7: grid/ and ops/ (request and expected), raw/ (expected error)
base = ROOT / "fixtures" / "contract-0.7"
counts = {"grid": 0, "ops": 0}
for folder in ("grid", "ops"):
    for path in sorted((base / folder).glob("*.json")):
        fixture = json.loads(path.read_text())
        expect(f"{folder}/{path.name} request", request_ok(fixture["request"]),
               "; ".join(branch_errors(REQUEST, fixture["request"], REQUEST, "$")[:3]))
        expect(f"{folder}/{path.name} expected", outcome_ok(fixture["expected"]),
               "; ".join(branch_errors(OUTCOME, fixture["expected"], OUTCOME, "$")[:3]))
        counts[folder] += 1
report.append(f"fixtures/contract-0.7 grid/ ({counts['grid']}) and ops/ ({counts['ops']}): every request accepted by the 0.7 request "
              f"schema and every expected document by the 0.7 outcome schema")

raw_total = raw_refused = raw_accepted = raw_not_json = 0
refused_names, accepted_names = [], []
for path in sorted((base / "raw").glob("*.json")):
    fixture = json.loads(path.read_text())
    expect(f"raw/{path.name} expected", outcome_ok(fixture["expected"]),
           "; ".join(branch_errors(OUTCOME, fixture["expected"], OUTCOME, "$")[:3]))
    raw_total += 1
    try:
        document = json.loads(fixture["input"]["text"])
    except (ValueError, KeyError):
        raw_not_json += 1
        continue
    if request_ok(document):
        raw_accepted += 1
        accepted_names.append(path.stem)
    else:
        raw_refused += 1
        refused_names.append(path.stem)
report.append(f"raw/ ({raw_total}): every expected error accepted by the 0.7 outcome schema; the request schema refuses "
              f"{raw_refused}, accepts {raw_accepted} that TimeTravel refuses, and {raw_not_json} are not a JSON document")

# 3. the class C probes (generated-0-6.jsonl lines 201 to 230) and the 200 seeded requests, rewritten to 0.7
generated = [json.loads(line) for line in (ROOT / "fixtures/compat/generated-0-6.jsonl").read_text().splitlines()]
assert len(generated) == 230
seeded_ok = sum(1 for request in generated[:200] if request_ok(at_0_7(request)))
expect("seeded requests at 0.7", seeded_ok == 200, f"{seeded_ok} of 200 accepted")
probe_rows = {}
for line in (base / "changes-probes-expected.tsv").read_text().splitlines():
    if line and not line.startswith("#"):
        columns = line.split("\t")
        probe_rows[columns[0]] = columns
expect("probe expected rows", len(probe_rows) == 30, str(len(probe_rows)))
valid_ok = empty_ok = malformed_refused = malformed_accepted = 0
for request in generated[200:230]:
    candidate = at_0_7(request)
    has = "changes" in candidate
    assert has
    entries = candidate["changes"]
    if entries == []:
        empty_ok += request_ok(candidate)
    elif request_ok(candidate):
        valid_ok += 1
    else:
        malformed_refused += 1
for row in probe_rows.values():
    if row[1] == "error":
        expect(f"{row[0]} expected error", outcome_ok(json.loads(row[4])))
report.append(f"30 class C probes rewritten to 0.7: {empty_ok} empty lists accepted; {valid_ok} requests with entries accepted "
              f"and {malformed_refused} refused by the request schema; each of the 30 expected errors in "
              f"changes-probes-expected.tsv is accepted by the outcome schema; the 200 seeded 0.6 requests, rewritten to 0.7, "
              f"are all accepted ({seeded_ok})")

# 4. the 0.6 fixtures at version 0.7 (request and expected with the version 0.7)
six = {"grid": 0, "ops": 0}
for folder in ("grid", "ops"):
    for path in sorted((ROOT / "fixtures" / "contract-0.6" / folder).glob("*.json")):
        fixture = json.loads(path.read_text())
        request, expected = fixture["request"], fixture["expected"]
        if request.get("version") != "0.6" or expected.get("version") != "0.6":
            continue
        expect(f"0.6 {folder}/{path.name} at 0.7 request", request_ok(at_0_7(request)))
        expect(f"0.6 {folder}/{path.name} at 0.7 expected", outcome_ok(at_0_7(expected)))
        six[folder] += 1
report.append(f"fixtures/contract-0.6 grid/ ({six['grid']}) and ops/ ({six['ops']}) at version 0.7: every request accepted by the "
              f"0.7 request schema and every expected document by the 0.7 outcome schema")

# 5. deliberately wrong documents are refused
worked = json.loads((base / "ops" / "worked-resolve-bar-starts-4-and-5.json").read_text())
good_request = worked["request"]
good_outcome = json.loads((base / "grid" / "unavailable-scope-grid-every-bar-of-the-range.json").read_text())["expected"]
coincidence = json.loads((base / "ops" / "worked-coincidence-3-and-4-bars-count-2.json").read_text())["expected"]
entry = good_request["changes"][0]


def with_changes(changes):
    copy = json.loads(json.dumps(good_request))
    copy["changes"] = changes
    return copy


def mutated(entry_edit):
    copy = json.loads(json.dumps(entry))
    entry_edit(copy)
    return copy


wrong_requests = {
    "at.bar 1": with_changes([mutated(lambda e: e["at"].update(bar=1))]),
    "at.bar 0": with_changes([mutated(lambda e: e["at"].update(bar=0))]),
    "at.bar as text": with_changes([mutated(lambda e: e["at"].update(bar="3"))]),
    "at.bar as 3.0": with_changes([mutated(lambda e: e["at"].update(bar=3.0))]),
    "at.span member": with_changes([mutated(lambda e: e["at"].update(span=1))]),
    "no at": with_changes([mutated(lambda e: e.pop("at"))]),
    "no tempo": with_changes([mutated(lambda e: e.pop("tempo"))]),
    "no meter": with_changes([mutated(lambda e: e.pop("meter"))]),
    "no beatGrouping": with_changes([mutated(lambda e: e.pop("beatGrouping"))]),
    "sampleRate in an entry": with_changes([mutated(lambda e: e.update(sampleRate=48000))]),
    "meter denominator 3": with_changes([mutated(lambda e: e["meter"].update(denominator=3))]),
    "tempo as a number": with_changes([mutated(lambda e: e.update(tempo=90))]),
    "257 entries": with_changes([entry] * 257),
    "changes not a list": with_changes({"at": {"bar": 3}}),
    "entry not an object": with_changes([3]),
}
refused = 0
for label, document in wrong_requests.items():
    if request_ok(document):
        failures.append(f"wrong request accepted: {label}")
    else:
        refused += 1
accepted_edges = {
    "256 entries": with_changes([entry] * 256),
    "empty list": with_changes([]),
    "at.bar 1010000": with_changes([mutated(lambda e: e["at"].update(bar=1010000))]),
    "at.bar 2": with_changes([mutated(lambda e: e["at"].update(bar=2))]),
    # an x-limit annotation only, as bar-number is in 0.6: the schema cannot refuse it (limit-exceeded in TimeTravel)
    "at.bar 1010001": with_changes([mutated(lambda e: e["at"].update(bar=1010001))]),
}
for label, document in accepted_edges.items():
    expect(f"edge request refused: {label}", request_ok(document))

run = good_outcome["unavailableSpans"][0]
wrong_outcomes = {
    "firstBar as text": {**good_outcome, "unavailableSpans": [{**run, "firstBar": "2"}]},
    "lastBar as text": {**good_outcome, "unavailableSpans": [{**run, "lastBar": "3"}]},
    "periodBars not a fraction": {**coincidence, "periodBars": "12"},
    "periodWholeNotes as a number": {**coincidence, "periodWholeNotes": 12},
    "version 0.8": {**good_outcome, "version": "0.8"},
    "10001 unavailable entries": {**good_outcome, "unavailableSpans": [run] * 10001},
    "an error with a number as limit value": {"kind": "error", "version": "0.7", "code": "limit-exceeded",
                                                "message": "m", "limit": {"name": "unavailable-entries", "value": 10000}},
}
refused_outcomes = 0
for label, document in wrong_outcomes.items():
    if outcome_ok(document):
        failures.append(f"wrong outcome accepted: {label}")
    else:
        refused_outcomes += 1
accepted_outcomes = {
    "10000 unavailable entries": {**good_outcome, "unavailableSpans": [run] * 10000},
    "the cap error": {"kind": "error", "version": "0.7", "code": "limit-exceeded", "message": "m",
                      "limit": {"name": "unavailable-entries", "value": "10000"}, "suggestion": "s"},
}
for label, document in accepted_outcomes.items():
    expect(f"edge outcome refused: {label}", outcome_ok(document))
report.append(f"{len(wrong_requests)} deliberately wrong requests (an at.bar of 0 or 1, text or 3.0, extra at member, "
              f"each missing entry member, sampleRate in an entry, 257 entries, and so on): {refused} refused by the request schema; "
              f"{len(accepted_edges)} edge requests (256 entries, [], at.bar 2 and 1,010,000, and at.bar 1,010,001, which is an x-limit "
              f"annotation only) accepted; "
              f"{len(wrong_outcomes)} wrong outcomes: {refused_outcomes} refused by the outcome schema; "
              f"{len(accepted_outcomes)} edge outcomes (10,000 entries, the cap error) accepted")

print("\n".join(report))
print("raw requests the request schema refuses:", ", ".join(refused_names))
print("raw requests the request schema accepts:", ", ".join(accepted_names))
if failures:
    print(f"FAILURES ({len(failures)}):")
    print("\n".join(failures[:40]))
    sys.exit(1)
print("OK: no unexpected result")
