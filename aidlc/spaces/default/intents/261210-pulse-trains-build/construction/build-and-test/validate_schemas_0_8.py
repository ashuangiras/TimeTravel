"""Validate the 0.8 JSON Schemas against real requests and answers (the planned schema validation).

Run from the repository root:
    PYTHONDONTWRITEBYTECODE=1 python3 <this file>
It needs `jsonschema` (MIT licence, open source), installed for this one check only into the git-ignored
`target/schema-validate` (`python3 -m pip install --target target/schema-validate jsonschema`); nothing in the
project depends on it. It reads `docs/schema/request-0.8.schema.json` and `docs/schema/outcome-0.8.schema.json`
(draft-07) and the release command-line tool `target/release/timetravel`.

Checked:
  1. every request of `fixtures/contract-0.8/` (ops, grid, and the raw inputs that parse as JSON) against the request
     schema when it is well formed, and every expected document against the outcome schema;
  2. the 0.7 fixture requests of `fixtures/contract-0.7/ops` and `grid` rewritten to 0.8: request schema, then the
     answer of the release tool against the outcome schema;
  3. the run-time pulse cases (PT1, PT2, PT13, GV1) of the agreement tests, request and answer;
  4. negative checks: documents the schema must refuse.
"""
import glob
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
sys.path.insert(0, str(ROOT / "target/schema-validate"))
from jsonschema import Draft7Validator  # noqa: E402

REQ = Draft7Validator(json.loads((ROOT / "docs/schema/request-0.8.schema.json").read_text()))
OUT = Draft7Validator(json.loads((ROOT / "docs/schema/outcome-0.8.schema.json").read_text()))
Draft7Validator.check_schema(REQ.schema)
Draft7Validator.check_schema(OUT.schema)
BIN = str(ROOT / "target/release/timetravel")

failures = []
counts = {"request ok": 0, "outcome ok": 0, "request refused (as expected)": 0, "outcome refused (as expected)": 0}


def check(kind, validator, doc, label, expect_valid=True):
    errors = sorted(validator.iter_errors(doc), key=lambda e: list(e.path))
    valid = not errors
    if valid == expect_valid:
        key = f"{kind} ok" if expect_valid else f"{kind} refused (as expected)"
        counts[key] += 1
    else:
        failures.append((label, kind, [e.message[:200] for e in errors[:2]]))


def answer(text):
    done = subprocess.run([BIN], input=text.encode(), capture_output=True, timeout=120)
    return json.loads((done.stdout or done.stderr).decode())


def req_text(request):
    return json.dumps(request, separators=(",", ":"))


# 1. the 0.8 fixtures
for path in sorted(glob.glob(str(ROOT / "fixtures/contract-0.8/*/*.json"))):
    doc = json.loads(Path(path).read_text())
    name = path.split("fixtures/")[1]
    if "request" in doc:
        check("request", REQ, doc["request"], name)
    check("outcome", OUT, doc["expected"], name)

# 2. the 0.7 fixtures, rewritten to 0.8, and the answers to them
rewritten = 0
for path in sorted(glob.glob(str(ROOT / "fixtures/contract-0.7/ops/*.json")) + glob.glob(str(ROOT / "fixtures/contract-0.7/grid/*.json"))):
    doc = json.loads(Path(path).read_text())
    request = doc.get("request")
    if not isinstance(request, dict) or request.get("version") != "0.7":
        continue
    request = dict(request, version="0.8")
    name = path.split("fixtures/")[1] + " at 0.8"
    check("request", REQ, request, name)
    check("outcome", OUT, answer(req_text(request)), name)
    rewritten += 1

# 3. the run-time pulse cases of the agreement tests
TL_PLAIN = {"tempo": {"value": "120", "note": "quarter"}, "meter": {"numerator": 4, "denominator": 4}, "beatGrouping": [1, 1, 1, 1], "sampleRate": 48000}
CHANGE_TEMPO = {"at": {"bar": 3}, "tempo": {"value": "90", "note": "quarter"}, "meter": {"numerator": 7, "denominator": 8}, "beatGrouping": [2, 2, 3]}
TL_PT2 = dict(TL_PLAIN, changes=[CHANGE_TEMPO])
TL_RATIO = {"tempo": {"value": "400/3", "note": "quarter"}, "meter": {"numerator": 4, "denominator": 4}, "beatGrouping": [1, 1, 1, 1], "sampleRate": 48000,
            "changes": [{"at": {"bar": 3}, "tempo": {"value": "267/2", "note": "quarter"}, "meter": {"numerator": 7, "denominator": 8}, "beatGrouping": [2, 2, 3]}]}
CYCLE = {"amount": {"numerator": "3", "denominator": "8"}, "unit": "whole-notes"}
ANCHOR = {"coordinate": {"bar": 1, "span": 1, "fraction": {"numerator": "0", "denominator": "1"}}}


def pulse_request(operation, timeline, first, end, **extra):
    return dict({"version": "0.8", "operation": operation, **timeline, "cycleLength": CYCLE, "anchor": ANCHOR,
                 "window": {"firstFrame": first, "endFrameExclusive": end}}, **extra)


cases = []
for operation in ("pulses", "pulse-count"):
    cases.append((f"PT1 {operation}", pulse_request(operation, TL_PLAIN, "0", "144000")))
    cases.append((f"PT2 {operation}", pulse_request(operation, TL_PT2, "0", "330000")))
    cases.append((f"PT13 {operation}", pulse_request(operation, TL_RATIO, "-86400", "260000")))
cases.append(("PT2 pulses nearest-frame + frameRounding", pulse_request("pulses", TL_PT2, "0", "330000", assign="nearest-frame", frameRounding="nearest")))
cases.append(("pulses limit refusal (PC2)", pulse_request("pulses", TL_PLAIN, "0", "960000000", cycleLength={"amount": {"numerator": "1", "denominator": "10"}, "unit": "frames"})))
cases.append(("pulse-count above 10,000 (PC2)", pulse_request("pulse-count", TL_PLAIN, "0", "960000000", cycleLength={"amount": {"numerator": "1", "denominator": "10"}, "unit": "frames"})))
points = [{"bar": b, "span": s, "fraction": {"numerator": n, "denominator": "2" if n == "1" else "1"}} for b, s, n in
          [(0, 1, "0"), (0, 4, "1"), (3, 1, "0"), (3, 3, "1"), (4, 1, "0")]]
cases.append(("GV1 resolve at 0.8", {"version": "0.8", "operation": "resolve", **TL_RATIO, "points": points}))
cases.append(("grid at 0.8, operation omitted", {"version": "0.8", **TL_PLAIN, "startBar": 1, "barCount": 1, "divisions": [5, 6]}))
for label, request in cases:
    check("request", REQ, request, label)
    check("outcome", OUT, answer(req_text(request)), label)

# 4. documents the schemas must refuse
good = pulse_request("pulses", TL_PLAIN, "0", "144000")
without_cycle = {k: v for k, v in good.items() if k != "cycleLength"}
check("request", REQ, without_cycle, "pulses without cycleLength", expect_valid=False)
check("request", REQ, dict(good, divisions=[2]), "pulses with divisions", expect_valid=False)
check("request", REQ, dict(good, operation="pulse-train"), "unknown operation name", expect_valid=False)
check("request", REQ, dict(pulse_request("pulse-count", TL_PLAIN, "0", "144000"), frameRounding="nearest"), "pulse-count with frameRounding", expect_valid=False)
check("outcome", OUT, {"kind": "pulses-result", "version": "0.8", "window": {"firstFrame": "0", "endFrameExclusive": "1", "frameCount": "1"}}, "pulses-result without positions", expect_valid=False)
check("outcome", OUT, {"kind": "pulse-train-result", "version": "0.8"}, "unknown outcome kind", expect_valid=False)

print("0.7 fixtures rewritten to 0.8 and answered:", rewritten)
for key, value in counts.items():
    print(f"  {key}: {value}")
if failures:
    print("FAILURES:")
    for item in failures:
        print("  ", item)
    sys.exit(1)
print("RESULT: every document is judged by the 0.8 schemas as expected")
