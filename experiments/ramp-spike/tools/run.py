#!/usr/bin/env python3
"""Driver of the ramp spike: send generated requests to the shipped contract 0.8 command line
tool, compare every output field with the independent Fraction oracle, scan bar by bar, and
report three failure classes apart:

  (a) input-limit failures: a tempo string fails the written limits (judged on the string
      actually sent). Counted before any wire call; one probe request confirms the engine
      refuses the same string, but the case is never counted as an engine refusal.
  (b) exact-output refusals: the engine refuses (`unrepresentable-value`, or the `pulses`
      limit) and the oracle's exact value proves the refusal is right.
  (c) oracle mismatches: any output field that differs, a refusal the oracle does not
      justify, a success the oracle says must be refused, or an accepted output above 2^127 - 1.

Standard library only. Run from the repository root, see README.md.
"""

import argparse
import json
import math
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction as F
from pathlib import Path

import gen
import oracle

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
OPS = gen.OPERATIONS
SCAN_OPS = ["resolve-start"] + OPS  # resolve-start feeds the batched cross-check


# ---------------------------------------------------------------- wire


def send(cli, req, timeout=120):
    proc = subprocess.run([cli], input=gen.dumps(req).encode(), capture_output=True, timeout=timeout)
    text = proc.stdout if proc.returncode == 0 else proc.stderr
    try:
        doc = json.loads(text)
    except ValueError:
        doc = {"kind": "error", "code": "unparsable-output", "raw": text[:200].decode("utf-8", "replace")}
    return proc.returncode, doc


def bits_over(maxmag):
    """log2 of how far above 2^127 - 1 an oracle magnitude is (positive when above)."""
    return math.log2(maxmag) - math.log2(oracle.BOUND)


def grid_boundary_explanation(req, model):
    """A diagnostic, never a pass: a `grid` refusal the oracle's per-component model does not
    expect. Hypothesis (found with the controls): the grid keeps each bar boundary as ONE
    reduced fraction, so it refuses when that fraction (frame * denominator + remainder
    numerator over the denominator) is above 2^127 - 1 even though every reported component
    (whole frame, remainder, elapsed seconds) fits. Returns a note when the boundary of a bar in
    the range is above the bound as one fraction, else None."""
    first, count = req["startBar"], req["barCount"]
    for bar in range(first, first + count + 1):
        t = model.bar_start(bar)
        if max(t.numerator, t.denominator) > oracle.BOUND:
            return "start of bar %d as one fraction has %d digits (above 2^127 - 1)" % (
                bar,
                max(len(str(t.numerator)), len(str(t.denominator))),
            )
    return None


def check(cli, req, model=None):
    """One request: engine against oracle. Returns a status dict."""
    try:
        exp = oracle.expected(req, model)
    except oracle.Unsupported as why:
        return {"status": "mismatch", "why": "oracle-unsupported: %s" % why, "diffs": []}
    rc, doc = send(cli, req)
    if doc.get("kind") == "error":
        code = doc.get("code")
        limit = (doc.get("limit") or {}).get("name")
        justified = exp.refusal == code and (code != "limit-exceeded" or limit == "pulses")
        if justified:
            return {
                "status": "refused",
                "code": code,
                "field": doc.get("field"),
                "oracle_maxmag": exp.maxmag,
                "oracle_bits_over": bits_over(exp.maxmag) if exp.maxmag > 0 else None,
                "oracle_digits": len(str(exp.maxmag)),
            }
        why = "engine refused (%s %s %s) where the oracle %s" % (
            code,
            doc.get("rule"),
            doc.get("field"),
            "expects success (largest component %d digits)" % len(str(exp.maxmag))
            if exp.refusal is None
            else "expects %s" % exp.refusal,
        )
        mism = {"status": "mismatch", "why": why, "diffs": [], "oracle_maxmag": exp.maxmag}
        if exp.refusal is None and req.get("operation", "grid") == "grid" and code == "unrepresentable-value":
            note = grid_boundary_explanation(req, model if model is not None else oracle.Map.from_request(req))
            if note:
                mism["explained"] = note
        return mism
    actual_max = oracle.max_component(doc)
    if actual_max > oracle.BOUND:
        return {"status": "mismatch", "why": "accepted output above 2^127 - 1", "diffs": [], "maxmag": actual_max}
    if exp.refusal:
        return {
            "status": "mismatch",
            "why": "engine accepted where the oracle expects %s (%s)" % (exp.refusal, exp.detail),
            "diffs": [],
            "oracle_maxmag": exp.maxmag,
        }
    diffs = oracle.compare(exp.result, doc)
    if diffs:
        return {"status": "mismatch", "why": "%d field difference(s)" % len(diffs), "diffs": diffs[:5]}
    return {"status": "ok", "maxmag": actual_max, "oracle_maxmag": exp.maxmag, "doc": doc}


# ---------------------------------------------------------------- scans


def model_for(m):
    return oracle.Map.from_request(gen._base("grid", m))


def scan(cli, m, op, deadline):
    """One request per bar, bar 1 to the last bar, in order."""
    geo = model_for(m)
    statuses = []
    first_refusal = None
    ok_after = []
    mismatches = []
    explained = 0
    ok_max = 0
    ok_docs = {}
    partial = False
    for bar in range(1, m["bars"] + 1):
        if time.monotonic() > deadline:
            partial = True
            break
        req = gen.request_for(op, m, bar, geo)
        r = check(cli, req, geo)
        if r["status"] == "ok":
            statuses.append("o")
            ok_max = max(ok_max, r["maxmag"])
            if op == "resolve-start":
                ok_docs[bar] = r["doc"]["points"][0]
            if first_refusal is not None:
                ok_after.append(bar)
        elif r["status"] == "refused":
            statuses.append("r")
            if first_refusal is None:
                first_refusal = {
                    "bar": bar,
                    "code": r["code"],
                    "field": r["field"],
                    "oracle_digits": r["oracle_digits"],
                    "oracle_bits_over_bound": r["oracle_bits_over"],
                }
        else:
            statuses.append("X")
            if r.get("explained"):
                explained += 1
            if len(mismatches) < 3:
                mismatches.append(
                    {"bar": bar, "why": r["why"], "diffs": r["diffs"], "explained": r.get("explained")}
                )
    out = {
        "op": op,
        "issued": len(statuses),
        "ok": statuses.count("o"),
        "refused": statuses.count("r"),
        "mismatch": statuses.count("X"),
        "mismatch_explained": explained,
        "first_refusal": first_refusal,
        "ok_after_first_refusal": ok_after,
        "statuses": "".join(statuses),
        "mismatch_examples": mismatches,
        "partial": partial,
    }
    if ok_max:
        bits, ratio = oracle.margin(ok_max)
        out["min_margin_bits"] = round(bits, 3)
        out["min_margin_ratio"] = float(ratio)
        out["max_ok_component_digits"] = len(str(ok_max))
    return out, ok_docs


def batched_cross_check(cli, m, scan_start, docs, deadline):
    """A batched resolve of every bar start against the one-per-bar results."""
    req = gen.batched_resolve(m)
    geo = model_for(m)
    r = check(cli, req, geo)
    one = scan_start
    first_ref = one["first_refusal"]["bar"] if one["first_refusal"] else None
    if r["status"] == "ok":
        pts = r["doc"]["points"]
        same = first_ref is None and all(docs.get(i + 1) == pts[i] for i in range(len(pts)))
        return {
            "batched": "ok",
            "points": len(pts),
            "agrees_with_per_bar": bool(same),
            "note": "" if same else "per-bar scan had a refusal or a different point",
        }
    if r["status"] == "refused":
        # all or nothing: the engine names the first refused point, the first per-bar refusal
        idx = None
        field = r.get("field") or ""
        if field.startswith("points[") and field.endswith("]"):
            idx = int(field[len("points["):-1]) + 1
        return {
            "batched": "refused",
            "field": field,
            "named_bar": idx,
            "first_per_bar_refusal": first_ref,
            "agrees_with_per_bar": idx is not None and idx == first_ref,
        }
    return {"batched": "mismatch", "why": r["why"], "agrees_with_per_bar": False}


def input_limit_probe(cli, m):
    """Class (a): the first tempo string that fails the written limits, and one probe request
    that shows the shipped tool refuses the same string for the same reason."""
    fails = m["input_limit_failures"]
    idx, rule = fails[0]
    geo = model_for(m)
    req = gen.request_for("resolve-start", m, 1, geo)
    rc, doc = send(cli, req)
    names = [doc.get("rule"), (doc.get("limit") or {}).get("name")]
    want_field = "tempo.value" if idx == 0 else "changes[%d].tempo.value" % (idx - 1)
    return {
        "steps_failing": len(fails),
        "of_steps": len(m["segments"]),
        "first_step": idx + 1,
        "first_rule": rule,
        "first_text": m["segments"][idx]["tempo_text"],
        "rules": sorted({r for _, r in fails}),
        "probe": {
            "engine_code": doc.get("code"),
            "engine_rule_or_limit": [n for n in names if n],
            "engine_field": doc.get("field"),
            "same_rule_and_field": rule in names and doc.get("field") == want_field,
        },
    }


def run_map(cli, m, deadline, pool, dump_dir=None):
    rec = {
        "case": m["case"],
        "rate": m["sample_rate"],
        "q": m["q"],
        "bars": m["bars"],
        "steps": len(m["segments"]),
        "tempo_texts_first_last": [m["segments"][0]["tempo_text"], m["segments"][-1]["tempo_text"]],
        "input_limit": None,
        "ops": {},
        "whole_map": [],
        "batched_resolve": None,
    }
    if m["input_limit_failures"]:
        rec["input_limit"] = input_limit_probe(cli, m)
        return rec
    if dump_dir is not None:
        geo = model_for(m)
        d = Path(dump_dir) / ("%s-%d-q%s" % (m["case"], m["sample_rate"], m["q"]))
        d.mkdir(parents=True, exist_ok=True)
        for op in OPS:
            (d / ("%s.json" % op)).write_text(gen.dumps(gen.request_for(op, m, m["bars"] // 2, geo)))
    futures = {op: pool.submit(scan, cli, m, op, deadline) for op in SCAN_OPS}
    docs = {}
    for op, fut in futures.items():
        res, ok_docs = fut.result()
        rec["ops"][op] = res
        if op == "resolve-start":
            docs = ok_docs
    rec["batched_resolve"] = batched_cross_check(cli, m, rec["ops"]["resolve-start"], docs, deadline)
    geo = model_for(m)
    for label, req in gen.whole_map_requests(m, geo):
        r = check(cli, req, geo)
        entry = {"request": label, "status": r["status"]}
        if r["status"] == "refused":
            entry.update(code=r["code"], field=r["field"], oracle_digits=r["oracle_digits"])
        elif r["status"] == "mismatch":
            entry.update(why=r["why"], diffs=r["diffs"], explained=r.get("explained"))
        else:
            bits, ratio = oracle.margin(r["maxmag"])
            entry["margin_bits"] = round(bits, 3)
        rec["whole_map"].append(entry)
    return rec


def classes(rec):
    a = rec["input_limit"]["steps_failing"] if rec["input_limit"] else 0
    ops = rec["ops"].values()
    b = sum(o["refused"] for o in ops) + sum(1 for w in rec["whole_map"] if w["status"] == "refused")
    c = sum(o["mismatch"] for o in ops) + sum(1 for w in rec["whole_map"] if w["status"] == "mismatch")
    if rec["batched_resolve"] and not rec["batched_resolve"].get("agrees_with_per_bar", True):
        c += 1
    ok = sum(o["ok"] for o in ops) + sum(1 for w in rec["whole_map"] if w["status"] == "ok")
    cx = sum(o["mismatch_explained"] for o in ops) + sum(
        1 for w in rec["whole_map"] if w["status"] == "mismatch" and w.get("explained")
    )
    return a, b, c, ok, cx


# ---------------------------------------------------------------- reporting


def md_summary(title, records, sha):
    lines = ["## " + title, "", "CLI build commit: `%s`" % sha, ""]
    lines += [
        "| case | rate | q | steps | (a) input-limit steps | requests ok | (b) exact-output refusals | (c) oracle mismatches | min margin bits (ok outputs) | first refusal |",
        "|---|---|---|---|---|---|---|---|---|---|",
    ]
    for rec in records:
        a, b, c, ok, cx = classes(rec)
        margins = [o["min_margin_bits"] for o in rec["ops"].values() if "min_margin_bits" in o]
        firsts = sorted(
            (o["first_refusal"]["bar"], op) for op, o in rec["ops"].items() if o["first_refusal"]
        )
        first = "%s bar %d" % (firsts[0][1], firsts[0][0]) if firsts else "-"
        a_text = "%d of %d (first step %d, %s)" % (
            a, rec["input_limit"]["of_steps"], rec["input_limit"]["first_step"], rec["input_limit"]["first_rule"]
        ) if rec["input_limit"] else "0"
        lines.append(
            "| %s | %s | %s | %d | %s | %d | %d | %s | %s | %s |"
            % (
                rec["case"],
                rec["rate"],
                rec["q"] if rec["q"] is not None else "-",
                rec["steps"],
                a_text,
                ok,
                b,
                "%d (%d explained, see grid note)" % (c, cx) if c else "0",
                "%.1f" % min(margins) if margins else "-",
                first,
            )
        )
    lines.append("")
    return "\n".join(lines)


def md_ops(title, records):
    lines = ["### " + title, "", "| case | rate | q | op | ok | (b) refused | (c) mismatch | first refusal bar | ok after first refusal | min margin bits | min margin ratio | oracle digits at first refusal |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for rec in records:
        for op, o in rec["ops"].items():
            fr = o["first_refusal"]
            lines.append(
                "| %s | %s | %s | %s | %d | %d | %d | %s | %s | %s | %s | %s |"
                % (
                    rec["case"],
                    rec["rate"],
                    rec["q"] if rec["q"] is not None else "-",
                    op,
                    o["ok"],
                    o["refused"],
                    o["mismatch"],
                    fr["bar"] if fr else "-",
                    len(o["ok_after_first_refusal"]) if fr else "-",
                    o.get("min_margin_bits", "-"),
                    "%.3g" % o["min_margin_ratio"] if "min_margin_ratio" in o else "-",
                    fr["oracle_digits"] if fr else "-",
                )
            )
    lines.append("")
    return "\n".join(lines)


def per_op_minimum(records):
    best = {}
    for rec in records:
        for op, o in rec["ops"].items():
            if "min_margin_bits" in o and (op not in best or o["min_margin_bits"] < best[op][0]):
                best[op] = (o["min_margin_bits"], o["min_margin_ratio"], "%s/%s/q%s" % (rec["case"], rec["rate"], rec["q"]))
    lines = ["### Smallest margin to 2^127 - 1 per operation (accepted outputs only)", "", "| op | min margin bits | min margin ratio | where |", "|---|---|---|---|"]
    for op in OPS + ["resolve-start"]:
        if op in best:
            lines.append("| %s | %s | %.3g | %s |" % (op, best[op][0], best[op][1], best[op][2]))
    lines.append("")
    return "\n".join(lines)


def git_head():
    return subprocess.run(["git", "-C", str(REPO), "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()


def selftest_strings():
    """Tempo strings of every map must parse back exactly (also guards the driver)."""
    for case in gen.CASES:
        for rate in gen.SAMPLE_RATES:
            for q in (gen.PRIMARY_Q,) + gen.OTHER_QS:
                for s in gen.ramp_map(case, rate, q)["segments"]:
                    if F(s["tempo_text"]) != s["tempo"]:
                        raise SystemExit("tempo string does not parse back: %s %s %s" % (case, rate, q))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--controls", action="store_true", help="the three control maps")
    ap.add_argument("--case", help="one ramp case R1..R4")
    ap.add_argument("--rate", type=int, help="one sample rate")
    ap.add_argument("--all", action="store_true", help="every case and rate")
    ap.add_argument("--q", default=str(gen.PRIMARY_Q), help="lattice q, or a comma list")
    ap.add_argument("--max-minutes", type=float, default=30.0, help="wall-clock limit; partial results are reported")
    ap.add_argument("--cli", default=str(REPO / "target/release/timetravel"))
    ap.add_argument("--out", default=str(REPO / "target/ramp-spike-out"), help="directory for the JSON and Markdown")
    ap.add_argument("--label", default=None)
    ap.add_argument("--workers", type=int, default=10)
    ap.add_argument("--dump-requests", default=None, help="write one request per operation per map here")
    args = ap.parse_args()

    selftest_strings()
    if not os.path.exists(args.cli):
        raise SystemExit("release CLI not found: %s (cargo build --release -p timetravel-cli --locked)" % args.cli)
    maps = []
    if args.controls:
        maps += [gen.control_map(k) for k in ("integers", "decimals", "repeated")]
    cases = [args.case] if args.case else (list(gen.CASES) if args.all else [])
    rates = [args.rate] if args.rate else list(gen.SAMPLE_RATES)
    for q in [int(x) for x in args.q.split(",")]:
        for case in cases:
            for rate in rates:
                maps.append(gen.ramp_map(case, rate, q))
    if not maps:
        ap.error("nothing to run: use --controls, --case or --all")

    label = args.label or ("controls" if args.controls and not cases else "q" + args.q.replace(",", "-"))
    sha = git_head()
    deadline = time.monotonic() + args.max_minutes * 60
    started = time.monotonic()
    records = []
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        for m in maps:
            if time.monotonic() > deadline:
                print("TIME LIMIT reached before %s %s q%s; partial results" % (m["case"], m["sample_rate"], m["q"]))
                break
            rec = run_map(args.cli, m, deadline, pool, args.dump_requests)
            records.append(rec)
            a, b, c, ok, cx = classes(rec)
            print("%-18s %6d q=%-4s (a)=%-3d ok=%-5d (b)=%-5d (c)=%-3d (explained %d)" % (rec["case"], rec["rate"], rec["q"], a, ok, b, c, cx), flush=True)
    elapsed = time.monotonic() - started
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    partial = any(o["partial"] for r in records for o in r["ops"].values()) or len(records) < len(maps)
    doc = {"label": label, "build_commit": sha, "seconds": round(elapsed, 1), "partial": partial, "maps": records}
    (out / ("%s.json" % label)).write_text(json.dumps(doc, indent=1))
    md = md_summary("Run %s" % label, records, sha) + "\n" + md_ops("Per operation", records) + "\n" + per_op_minimum(records)
    (out / ("%s.md" % label)).write_text(md)
    totals = [sum(x) for x in zip(*(classes(r) for r in records))] if records else [0, 0, 0, 0, 0]
    print("TOTAL (a) input-limit steps=%d ok=%d (b) exact-output refusals=%d (c) oracle mismatches=%d (of which explained %d); %.1f s%s" % (totals[0], totals[3], totals[1], totals[2], totals[4], elapsed, "; PARTIAL" if partial else ""))
    return 1 if totals[2] - totals[4] else 0


if __name__ == "__main__":
    sys.exit(main())
