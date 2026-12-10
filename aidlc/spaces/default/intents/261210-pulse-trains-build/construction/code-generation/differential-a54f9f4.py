"""One-off differential: the a54f9f4 release CLI against the 6e84039 release CLI on seeded mutated requests.

    python3 differential-a54f9f4.py <requests> <seed>      (run from the repository root)

Requests that name 0.1 to 0.7 must give identical stdout, stderr and exit code on both builds (this includes
`pulses` and `pulse-count`, an unknown operation before 0.8). A request that names 0.8 and one of the ten
earlier operations is compared with the same request at 0.7 on the old build, with the version of the answer
changed back to 0.8. The supported-version list in an unsupported-version error is the one intended change.
"""
import glob
import json
import random
import subprocess
import sys

OLD = "target/diff-a54f9f4/target/release/timetravel"
NEW = "target/release/timetravel"
N = int(sys.argv[1])
SEED = int(sys.argv[2])
TEN = ["grid", "resolve", "reexpress", "locate", "offset", "phase", "unphase", "coincidence", "window", "count"]
NAMES = TEN + ["pulses", "pulse-count", "zzz", "Pulses", "pulse_count"]
EXTRA = ["window", "cycleLength", "anchor", "assign", "frameRounding", "changes", "divisions", "points", "operation"]


def corpus():
    bases = []
    for path in glob.glob("fixtures/compat/generated-0-*.jsonl") + ["fixtures/matrix/requests.jsonl"]:
        for line in open(path):
            line = line.strip()
            if line:
                bases.append(line)
    for path in glob.glob("fixtures/**/*.json", recursive=True):
        try:
            doc = json.load(open(path))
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
        for k, v in node.items():
            yield from leaves(v, path + (k,))
    elif isinstance(node, list):
        for i, v in enumerate(node):
            yield from leaves(v, path + (i,))
    else:
        yield path


def get(node, path):
    for p in path:
        node = node[p]
    return node


def put(node, path, value):
    for p in path[:-1]:
        node = node[p]
    node[path[-1]] = value


def mutate(text, rng):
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
            doc["version"] = rng.choice(["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"])
        elif kind == 1:
            doc["operation"] = rng.choice(NAMES)
        elif kind == 2 and paths:
            p = rng.choice(paths)
            v = get(doc, p)
            if isinstance(v, int) and not isinstance(v, bool):
                put(doc, p, rng.choice([v + 1, v - 1, 0, 1, 2 * v, 10**9, -1]))
            elif isinstance(v, str) and v.lstrip("-").isdigit():
                put(doc, p, str(int(v) + rng.choice([-1, 1, 7, 1000])))
        elif kind == 3 and paths:
            p = rng.choice(paths)
            if len(p) > 0 and isinstance(get(doc, p[:-1]), dict):
                del get(doc, p[:-1])[p[-1]]
        elif kind == 4:
            doc[rng.choice(EXTRA)] = rng.choice([None, 1, "x", [], {}, {"firstFrame": "0", "endFrameExclusive": "9"}])
        elif kind == 5 and paths:
            put(doc, rng.choice(paths), rng.choice([None, "", "x", True, 1.5]))
        elif kind == 6:
            doc["version"] = rng.choice(["0.7", "0.8"])
    return json.dumps(doc, separators=(",", ":"))


def run(binary, text):
    done = subprocess.run([binary], input=text.encode(), capture_output=True, timeout=60)
    return done.stdout, done.stderr, done.returncode


def main():
    rng = random.Random(SEED)
    bases = corpus()
    same = rewrite_same = skipped = 0
    bad = []
    for i in range(N):
        text = mutate(rng.choice(bases), rng)
        try:
            doc = json.loads(text)
            version = doc.get("version") if isinstance(doc, dict) else None
            op = doc.get("operation", "grid") if isinstance(doc, dict) else None
        except Exception:
            version = op = None
        if version == "0.8":
            if op not in TEN:
                skipped += 1
                continue
            old_text = text.replace('"version":"0.8"', '"version":"0.7"', 1)
            o = run(OLD, old_text)
            n = run(NEW, text)
            expected = tuple(
                x.replace(b'"version":"0.7"', b'"version":"0.8"', 1) if k < 2 else x for k, x in enumerate(o)
            )
            if expected == n:
                rewrite_same += 1
            else:
                bad.append((i, text, o, n))
        else:
            o = run(OLD, text)
            n = run(NEW, text)
            if b"unsupported-version" in o[1]:
                o = (o[0],
                     o[1].replace(b"0.6, 0.7.", b"0.6, 0.7, 0.8.").replace(b'"0.6","0.7"]', b'"0.6","0.7","0.8"]'),
                     o[2])
            if o == n:
                same += 1
            else:
                bad.append((i, text, o, n))
    print(f"seed {SEED}: requests {N}; identical (versions 0.1-0.7, malformed or unversioned) {same}; "
          f"0.8 equals 0.7 with the version changed {rewrite_same}; skipped (0.8 naming a new or unknown operation) {skipped}; DIFFERENT {len(bad)}")
    for i, text, o, n in bad[:5]:
        print("DIFF", i, text[:300])
        print("  old", o[0][:200], o[1][:200], o[2])
        print("  new", n[0][:200], n[1][:200], n[2])
    sys.exit(1 if bad else 0)


main()
