#!/usr/bin/env python3
"""Differential check: a previous release's command line tool against the current one.

    python3 scripts/differential.py <old-binary> <new-binary> <requests> <seed>
    python3 scripts/differential.py --self-test [binary]

Standard library only. Run from anywhere; the corpus is read from the repository the script
lives in (fixtures only, nothing is written). It is not part of scripts/check.sh: it needs an
old build, so it is run at the freeze of each stage.

What it does. It takes the committed requests (the matrix, the seeded compatibility variants,
the grid and operation examples and the raw cases), mutates each with a seeded generator (a
changed version, a changed or unknown operation name, a changed number, a dropped member, an
extra member, a changed type) and feeds the same text to both binaries. It compares stdout,
stderr and the exit code. Two changes between releases are expected, and both are derived, not
written into this file:

1. The list of supported versions. Both binaries are asked about an unsupported version
   (`{"version":"99.0"}`); the list each reports is read from its own answer, and the old
   binary's rendering (in the message and in `supportedVersions`) is rewritten to the new one's
   before the comparison.
2. Versions only the new release has. A request that names such a version is compared with
   the same request naming the old release's latest version, answered by the old binary, with
   the version in its answer rewritten back. The one exception is an operation only the new
   binary has: the script asks each binary about every operation name the mutator can write
   (`{"version":<latest>,"operation":<name>}`), and a name the new binary accepts and the old one
   rejects is a "new operation". A request naming one is not compared (there is nothing to
   compare it with); it is run on the new binary, which must answer, and is counted apart. A
   made-up name (`zzz`, the empty name) is unknown to both binaries and is compared like any
   other request. The error for an unknown operation lists the allowed operations, so that
   message is read from each binary (for a made-up name) and the old rendering is rewritten to
   the new one's on these requests too.

Every other request must give identical stdout, stderr and exit code. Exit status 0 means no
difference; 1 means at least one (the first five are printed); 2 means a usage error.

Procedure for the old build (a temporary worktree under target/, removed afterwards):

    git worktree add --detach target/diff-OLD <old-commit>
    (cd target/diff-OLD && cargo build --release -p timetravel-cli --locked)
    cargo build --release -p timetravel-cli --locked
    PYTHONDONTWRITEBYTECODE=1 python3 scripts/differential.py \\
        target/diff-OLD/target/release/timetravel target/release/timetravel 20000 <seed>
    git worktree remove --force target/diff-OLD

`--self-test` shows that two copies of one binary give 0 differences, that a seed is
deterministic (and a different seed is not the same list), and that a deliberately altered
answer is detected.
"""
import concurrent.futures
import glob
import json
import os
import random
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

OPERATIONS = [
    "grid", "resolve", "reexpress", "locate", "offset", "phase", "unphase",
    "coincidence", "window", "count", "pulses", "pulse-count",
]
NAMES = OPERATIONS + ["zzz", "Pulses", "pulse_count", ""]
EXTRA = [
    "window", "cycleLength", "anchor", "assign", "frameRounding", "changes", "divisions",
    "points", "times", "items", "sampleRates", "cycleLengths", "count", "operation",
]
PROBE = '{"version":"99.0"}'


def corpus():
    """The committed request texts, in a fixed order."""
    bases = []
    paths = sorted(glob.glob(os.path.join(ROOT, "fixtures/compat/generated-0-*.jsonl")))
    paths.append(os.path.join(ROOT, "fixtures/matrix/requests.jsonl"))
    for path in paths:
        with open(path, encoding="utf-8") as handle:
            for line in handle:
                line = line.strip()
                if line:
                    bases.append(line)
    for path in sorted(glob.glob(os.path.join(ROOT, "fixtures/**/*.json"), recursive=True)):
        try:
            with open(path, encoding="utf-8") as handle:
                doc = json.load(handle)
        except Exception:
            continue
        if not isinstance(doc, dict):
            continue
        if isinstance(doc.get("request"), dict):
            bases.append(json.dumps(doc["request"], separators=(",", ":")))
        elif isinstance(doc.get("input"), dict) and isinstance(doc["input"].get("text"), str):
            bases.append(doc["input"]["text"])
    return bases


def leaves(node, path=()):
    if isinstance(node, dict):
        for key, value in node.items():
            yield from leaves(value, path + (key,))
    elif isinstance(node, list):
        for index, value in enumerate(node):
            yield from leaves(value, path + (index,))
    else:
        yield path


def get(node, path):
    for part in path:
        node = node[part]
    return node


def put(node, path, value):
    for part in path[:-1]:
        node = node[part]
    node[path[-1]] = value


def mutate(text, rng, versions):
    """One seeded mutation of a request text (zero to three changes)."""
    try:
        doc = json.loads(text)
    except Exception:
        return text
    if not isinstance(doc, dict):
        return text
    for _ in range(rng.choice([0, 1, 1, 2, 3])):
        kind = rng.randrange(7)
        paths = list(leaves(doc))
        if kind == 0:
            doc["version"] = rng.choice(versions)
        elif kind == 1:
            doc["operation"] = rng.choice(NAMES)
        elif kind == 2 and paths:
            path = rng.choice(paths)
            value = get(doc, path)
            if isinstance(value, int) and not isinstance(value, bool):
                put(doc, path, rng.choice([value + 1, value - 1, 0, 1, 2 * value, 10**9, -1]))
            elif isinstance(value, str) and value.lstrip("-").isdigit():
                put(doc, path, str(int(value) + rng.choice([-1, 1, 7, 1000])))
        elif kind == 3 and paths:
            path = rng.choice(paths)
            if len(path) > 0 and isinstance(get(doc, path[:-1]), dict):
                del get(doc, path[:-1])[path[-1]]
        elif kind == 4:
            doc[rng.choice(EXTRA)] = rng.choice(
                [None, 1, "x", [], {}, {"firstFrame": "0", "endFrameExclusive": "9"}]
            )
        elif kind == 5 and paths:
            put(doc, rng.choice(paths), rng.choice([None, "", "x", True, 1.5]))
        elif kind == 6:
            doc["version"] = rng.choice(versions[-3:])
    return json.dumps(doc, separators=(",", ":"))


def make_requests(bases, count, seed, versions):
    """The seeded list of mutated requests: the same seed gives the same list."""
    rng = random.Random(seed)
    return [mutate(rng.choice(bases), rng, versions) for _ in range(count)]


def runner(binary):
    def run(text):
        done = subprocess.run([binary], input=text.encode(), capture_output=True, timeout=60)
        return done.stdout, done.stderr, done.returncode

    return run


def probe(run):
    """What a binary says about an unsupported version: its list and its two renderings."""
    stdout, stderr, _ = run(PROBE)
    for stream in (stderr, stdout):
        text = stream.decode("utf-8", "replace")
        listed = re.search(r'"supportedVersions":\[[^\]]*\]', text)
        message = re.search(r"Supported versions: [0-9][0-9., ]*[0-9]\.", text)
        if listed and message:
            versions = json.loads("{" + listed.group(0) + "}")["supportedVersions"]
            return versions, listed.group(0), message.group(0)
    raise SystemExit("the binary gave no supportedVersions answer to " + PROBE)


def version_key(text):
    return tuple(int(part) for part in text.split("."))


def replace_both(streams, old, new):
    return tuple(
        part.replace(old.encode(), new.encode()) if index < 2 else part
        for index, part in enumerate(streams)
    )


def knows_operation(run, latest, name):
    """Whether a binary accepts an operation name: it must not answer `allowed-value` at `operation`."""
    stdout, stderr, _ = run(json.dumps({"version": latest, "operation": name}, separators=(",", ":")))
    blob = stdout + stderr
    return not (b'"field":"operation"' in blob and b'"rule":"allowed-value"' in blob)


def compare(old_run, new_run, requests, workers=8):
    """Runs every request on both binaries and sorts the results; returns a report."""
    old_versions, old_list, old_message = probe(old_run)
    new_versions, new_list, new_message = probe(new_run)
    old_latest = max(old_versions, key=version_key)
    new_latest = max(new_versions, key=version_key)
    added = sorted(set(new_versions) - set(old_versions), key=version_key)
    # The operations only the new binary has, derived by asking each binary about every name the
    # mutator can write; a made-up name is unknown to both, so it is compared like any request.
    new_ops = {
        name for name in NAMES
        if knows_operation(new_run, new_latest, name) and not knows_operation(old_run, old_latest, name)
    }

    # The allowed operations are listed in the message of the unknown-operation error, so that
    # message differs between releases at the added versions; it is read from each binary.
    def operation_message(run, latest):
        blob = (lambda out: (out[0] + out[1]).decode("utf-8", "replace"))(
            run(json.dumps({"version": latest, "operation": "zz"}, separators=(",", ":")))
        )
        found = re.search(r"Operation must be one of [^\"]*?\.", blob)
        return found.group(0) if found else None

    old_op_message = operation_message(old_run, old_latest)
    new_op_message = operation_message(new_run, new_latest)

    def judge(text):
        try:
            doc = json.loads(text)
        except Exception:
            doc = None
        version = doc.get("version") if isinstance(doc, dict) else None
        if version in added:
            operation = doc.get("operation") if isinstance(doc, dict) else None
            if isinstance(operation, str) and operation in new_ops:
                # Only the new binary has this operation: nothing to compare, but it must answer.
                new = new_run(text)
                return ("new-operation", None) if (new[0] or new[1]) else ("different", ((b"", b"", 0), new))
            old_text = text.replace('"version":"%s"' % version, '"version":"%s"' % old_latest, 1)
            old = old_run(old_text)
            expected = replace_both(old, '"version":"%s"' % old_latest, '"version":"%s"' % version)
            if old_op_message and new_op_message:
                expected = replace_both(expected, old_op_message, new_op_message)
            new = new_run(text)
            return ("renamed-version", None) if expected == new else ("different", (old, new))
        old = old_run(text)
        new = new_run(text)
        old = replace_both(old, old_list, new_list)
        old = replace_both(old, old_message, new_message)
        return ("identical", None) if old == new else ("different", (old, new))

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        results = list(pool.map(judge, requests))
    counts = {"identical": 0, "renamed-version": 0, "new-operation": 0, "different": 0}
    bad = []
    for index, (label, detail) in enumerate(results):
        counts[label] += 1
        if label == "different":
            bad.append((index, requests[index], detail[0], detail[1]))
    return {
        "counts": counts,
        "bad": bad,
        "old_versions": old_versions,
        "new_versions": new_versions,
        "added": added,
    }


def report(result, seed, count):
    counts = result["counts"]
    print(
        "seed %s: requests %d; supported versions old %s, new %s (added %s); "
        "identical (after the supported-version list) %d; added-version request equals the old "
        "latest with the version changed %d; new operation (run on the new binary only, not compared) %d; DIFFERENT %d"
        % (
            seed, count, ",".join(result["old_versions"]), ",".join(result["new_versions"]),
            ",".join(result["added"]) or "none", counts["identical"], counts["renamed-version"],
            counts["new-operation"], counts["different"],
        )
    )
    for index, text, old, new in result["bad"][:5]:
        print("DIFF", index, text[:300])
        print("  old", old[0][:200], old[1][:200], old[2])
        print("  new", new[0][:200], new[1][:200], new[2])


def self_test(binary):
    if binary is None:
        for candidate in ("target/release/timetravel", "target/debug/timetravel"):
            if os.path.exists(os.path.join(ROOT, candidate)):
                binary = os.path.join(ROOT, candidate)
                break
    if binary is None or not os.path.exists(binary):
        raise SystemExit("self-test: no binary; build one (cargo build --release -p timetravel-cli) or pass its path")
    bases = corpus()
    assert len(bases) > 2000, "the corpus shrank: %d" % len(bases)
    run = runner(binary)
    versions = sorted(probe(run)[0], key=version_key)
    versions = versions + ["0.%d" % (int(versions[-1].split(".")[1]) + 1)]

    first = make_requests(bases, 400, 7, versions)
    assert first == make_requests(bases, 400, 7, versions), "the same seed gave different requests"
    assert first != make_requests(bases, 400, 8, versions), "two seeds gave the same requests"
    print("self-test: seed 7 is deterministic over 400 requests; seed 8 differs")

    same = compare(run, run, first)
    report(same, 7, len(first))
    assert same["counts"]["different"] == 0, "identical binaries must give 0 differences"
    assert same["counts"]["identical"] == len(first), "with identical binaries every request is identical"

    def altered(text):
        out = run(text)
        return (out[0] + b"x" if out[0] else out[0], out[1], out[2])

    detected = compare(run, altered, first)
    print("self-test: an answer altered on purpose is detected in %d of %d requests"
          % (detected["counts"]["different"], len(first)))
    assert detected["counts"]["different"] > 0, "the comparison cannot see a difference"
    print("self-test: ok")


def main(argv):
    if len(argv) >= 2 and argv[1] == "--self-test":
        self_test(argv[2] if len(argv) > 2 else None)
        return 0
    if len(argv) != 5:
        print(__doc__.split("\n\n")[0], file=sys.stderr)
        return 2
    old_binary, new_binary, count, seed = argv[1], argv[2], int(argv[3]), int(argv[4])
    for binary in (old_binary, new_binary):
        if not os.path.exists(binary):
            print("no such binary: " + binary, file=sys.stderr)
            return 2
    old_run, new_run = runner(old_binary), runner(new_binary)
    new_versions = sorted(probe(new_run)[0], key=version_key)
    versions = sorted(set(new_versions) | set(probe(old_run)[0]), key=version_key)
    versions.append("0.%d" % (int(versions[-1].split(".")[1]) + 1))
    requests = make_requests(corpus(), count, seed, versions)
    result = compare(old_run, new_run, requests)
    report(result, seed, count)
    return 1 if result["bad"] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
