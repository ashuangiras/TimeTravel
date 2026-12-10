import hashlib
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import generate_fixtures as G
import generate_fixtures_0_5 as G5
import model_0_6 as M6
from model_0_5 import TL5

ROOT = HERE.parents[1]
OUT = "fixtures/contract-0.7/grid"
TA = TL5("120", "quarter", 4, 4, [1, 1, 1, 1], 48000)
SCRIPTS = ("model.py", "model_0_5.py", "model_0_6.py", "generate_fixtures.py",
           "generate_fixtures_0_5.py", "probe_results_0_7.py")


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def recorded_request_digest(record, label):
    rows = [line.split("\t") for line in (ROOT / "fixtures/compat" / record).read_text().splitlines()
            if line.startswith(label + "\t")]
    assert len(rows) == 1, label
    return rows[0][4]


def probes():
    return [
        ("tempo-ratio-original-probe-at-0-7",
         "The exact request of contract-0.5/raw/tempo-ratio-at-0-6 as it was written from contract 0.6 until contract 0.7 (before it was retargeted to 0.9, because contract 0.8 made 0.8 a supported version): a grid at the ratio tempo 400/3 that names 0.7. The 0.6 build refused it as an unsupported version; the 0.7 build answers it with the 0.6 answer and the version 0.7.",
         G5.grid_text("0.7", "400/3"),
         "live/contract-0.5/raw/tempo-ratio-at-0-6"),
        ("version-0-7-original-probe-at-0-7",
         "The exact request of contract-0.6/raw/version-0-7-is-unsupported as it was written until contract 0.7 (before it was retargeted to 0.9, because contract 0.8 made 0.8 a supported version): a one-bar grid at 120 BPM, 4/4, 48 kHz with no divisions that names 0.7. The 0.6 build refused it as an unsupported version; the 0.7 build answers it with the 0.6 answer and the version 0.7.",
         G.request(None, TA, "0.7", startBar=1, barCount=1, divisions=[]),
         "c06/raw/version-0-7-is-unsupported"),
    ]


def build():
    files = {}
    for name, description, request, label in probes():
        data = G.compact(request).encode("utf-8")
        assert sha256(data) == recorded_request_digest("outcomes-0-6.tsv", label), label
        fixture = {"name": name, "description": description, "request": request,
                   "expected": M6.answer(request)}
        assert fixture["expected"]["version"] == "0.7"
        files[f"{OUT}/{name}.json"] = G.result_text(fixture).encode("utf-8")
    lines = {f"fixtures/derivation/{script}": sha256((HERE / script).read_bytes()) for script in SCRIPTS}
    lines.update({path: sha256(data) for path, data in files.items()})
    manifest = "".join(f"{digest}  {path}\n" for path, digest in sorted(lines.items())).encode("utf-8")
    return files, manifest


def main():
    files, manifest = build()
    manifest_path = HERE / "MANIFEST-0.7.sha256"
    if "--check" in sys.argv:
        for path, data in files.items():
            assert (ROOT / path).read_bytes() == data, path
        assert manifest_path.read_bytes() == manifest
        print("probe results match:", len(files), "files,", sum(len(d) for d in files.values()), "bytes")
        return
    for path, data in files.items():
        target = ROOT / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    manifest_path.write_bytes(manifest)
    print("written:", len(files), "files,", sum(len(d) for d in files.values()), "bytes")


if __name__ == "__main__":
    main()
