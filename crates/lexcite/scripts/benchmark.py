#!/usr/bin/env python3
"""Benchmark lexcite and compare the result with the saved baseline.

usage: python3 scripts/benchmark.py --corpus DIR [--bin ../../target/release/lexcite] [--update-baseline] [--no-gate]

The corpus is not part of this repository. DIR (or the LEXCITE_CORPUS variable) holds works.csv,
work_relations.csv, citations.v1.jsonl, gold/v1/*.jsonl and baseline.json.

Measures, with the release binary:
  extraction   gold title records (tests/data/edge_cases.v1.jsonl, plus every record
               of the corpus gold/v1/*.jsonl whose review_status is reviewed or adjudicated),
               scored field by field with scripts/compare.py
  citations    gold citation records (the corpus citations.v1.jsonl), scored with
               scripts/compare_citations.py
  corpus       the corpus works.csv: families, sufficiency, flags, subjects, schema validity,
               shared identity keys, corpus dates that differ from the title
  relations    citations found in the corpus titles, resolved against the corpus,
               compared with the corpus work_relations.csv
  speed        best of three runs of `parse` over the corpus

Writes benchmarks/latest.json and prints each metric beside the baseline
(the corpus baseline.json). The run fails (exit 1) when a quality metric
falls below the baseline or a record breaks the schema; --no-gate only reports.
--update-baseline saves this run as the new baseline.
"""
import argparse
import os
import collections
import csv
import importlib.util
import json
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Metrics where a lower value than the baseline is a regression.
GATED = [
    "extraction.records_exact",
    "extraction.field_accuracy",
    "citations.f1",
    "citations.work_type",
    "citations.numbers",
    "citations.date",
    "citations.relation",
    "corpus.sufficient",
    "relations.resolved",
]
# Metrics where a higher value than the baseline is a regression.
GATED_DOWN = ["corpus.schema_invalid", "corpus.unparseable", "corpus.insufficient", "corpus.subject_ambiguous"]


def module(name):
    spec = importlib.util.spec_from_file_location(name, ROOT / "scripts" / f"{name}.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def run(binary, args, stdin=None):
    out = subprocess.run([binary, *args], input=stdin, check=True, capture_output=True, text=True).stdout
    return [json.loads(line) for line in out.splitlines() if line.strip()]


def load(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def extraction(binary, corpus_dir):
    compare = module("compare")
    gold = load(ROOT / "tests/data/edge_cases.v1.jsonl")
    for path in sorted((corpus_dir / "gold").glob("*/*.jsonl")):
        gold += [
            r for r in load(path)
            if "acts" in r and r.get("annotation", {}).get("review_status") in ("reviewed", "adjudicated")
        ]
    pred = {r["title"]: r for r in run(binary, ["parse"], "\n".join(r["title"] for r in gold) + "\n")}
    exact = fields = ok = 0
    for g in gold:
        gf, pf = compare.fields(g), compare.fields(pred.get(g["title"], {"acts": [], "flags": [], "identity": {"basis": [], "sufficiency": None}, "family": None, "jurisdiction": {}}))
        keys = set(gf) | set(pf)
        good = sum(1 for k in keys if gf.get(k) == pf.get(k))
        fields += len(keys)
        ok += good
        exact += good == len(keys)
    return {
        "records": len(gold),
        "records_exact": round(exact / len(gold), 4),
        "field_accuracy": round(ok / fields, 4) if fields else None,
    }


def citations(binary, corpus_dir):
    cc = module("compare_citations")
    gold = load(corpus_dir / "citations.v1.jsonl")
    pred = run(binary, ["cite"], "\n".join(r["text"] for r in gold) + "\n")
    totals, diffs = cc.score(gold, pred)
    s = cc.summary(totals["all"])
    return {"records": len(gold), "citations": s["gold"], **{k: s[k] for k in ("precision", "recall", "f1", "work_type", "numbers", "date", "relation")}}


def schema_invalid(records):
    try:
        from jsonschema import Draft202012Validator
    except ImportError:
        return None
    v = Draft202012Validator(json.loads((ROOT / "schema/annotation.schema.v1.json").read_text(encoding="utf-8")))
    return sum(1 for r in records if not v.is_valid(r))


def corpus(binary, works):
    records = run(binary, ["parse", "-i", works])
    norm = run(binary, ["normalize", "-i", works])
    suff = collections.Counter(r["identity"]["sufficiency"] for r in records)
    flags = collections.Counter(f for r in records for f in r["flags"])
    keys = collections.Counter(n["key"] for n in norm if n["key"])
    conflicts = 0
    for r in records:
        acts = r["acts"]
        day = acts[0]["date"].get("iso") if acts else None
        csv_date = r["source"].get("csv_date")
        if day and len(day) == 10 and csv_date and csv_date != day:
            conflicts += 1
    return {
        "titles": len(records),
        "schema_invalid": schema_invalid(records),
        "sufficient": suff["sufficient"],
        "partial": suff["partial"],
        "insufficient": suff["insufficient"],
        "unparseable": flags["unparseable"],
        "subject_clear": sum(1 for r in records if (r.get("subject") or {}).get("status") == "clear"),
        "subject_ambiguous": sum(1 for r in records if (r.get("subject") or {}).get("status") == "ambiguous"),
        "cites_other_acts": flags["cites_other_acts"],
        "families": dict(sorted(collections.Counter(r["family"] for r in records).items())),
        "keys": sum(1 for n in norm if n["key"]),
        "shared_keys": sum(1 for v in keys.values() if v > 1),
        "keys": sum(1 for n in norm if n["keys"]),
        "csv_date_conflicts": conflicts,
    }


def relations(binary, works, relations_csv):
    out = run(binary, ["cite", "--title", "-i", works, "--index", works])
    cited = [(c["id"], x) for c in out for x in c["citations"] if x["role"] == "cited"]
    found = {(i, x["resolved_work_id"]) for i, x in cited if x.get("resolved_work_id")}
    rels = list(csv.DictReader(open(relations_csv, encoding="utf-8")))
    known = {(r["source_work_id"], r["target_work_id"]) for r in rels}
    known |= {(t, s) for s, t in known}
    non_visa = [r for r in rels if r["relation"] != "based-on"]
    return {
        "cited": len(cited),
        "identifiable": sum(1 for _, x in cited if x["keys"]),
        "resolved": sum(1 for _, x in cited if x.get("resolved_work_id")),
        "with_relation": sum(1 for _, x in cited if x.get("relation")),
        "platform_non_visa": len(non_visa),
        # A title names the other act whichever way the platform stores the relation.
        "platform_recovered": sum(
            1 for r in non_visa
            if (r["source_work_id"], r["target_work_id"]) in found or (r["target_work_id"], r["source_work_id"]) in found
        ),
        "not_in_platform": len(found - known),
    }


def speed(binary, works):
    best = None
    for _ in range(3):
        t = time.perf_counter()
        subprocess.run([binary, "parse", "-i", works], check=True, capture_output=True)
        d = time.perf_counter() - t
        best = d if best is None else min(best, d)
    return {"parse_seconds": round(best, 3)}


def flatten(d, prefix=""):
    out = {}
    for k, v in d.items():
        key = f"{prefix}{k}"
        if isinstance(v, dict) and k != "families":
            out.update(flatten(v, key + "."))
        else:
            out[key] = v
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default=str(ROOT.parent.parent / "target/release/lexcite"))
    ap.add_argument("--corpus", default=os.environ.get("LEXCITE_CORPUS"))
    ap.add_argument("--update-baseline", action="store_true")
    ap.add_argument("--no-gate", action="store_true")
    a = ap.parse_args()
    if not a.corpus or not Path(a.corpus).is_dir():
        print("no corpus: pass --corpus DIR or set LEXCITE_CORPUS (the corpus is not part of this repository)", file=sys.stderr)
        return 2
    corpus_dir = Path(a.corpus)
    a.works = str(corpus_dir / "works.csv")
    a.relations = str(corpus_dir / "work_relations.csv")
    if not Path(a.bin).exists():
        print(f"no binary at {a.bin}; run `cargo build --release` first", file=sys.stderr)
        return 2

    version = subprocess.run([a.bin, "--version"], capture_output=True, text=True).stdout.strip()
    result = {
        "binary": version,
        "extraction": extraction(a.bin, corpus_dir),
        "citations": citations(a.bin, corpus_dir),
        "corpus": corpus(a.bin, a.works),
        "relations": relations(a.bin, a.works, a.relations),
        "speed": speed(a.bin, a.works),
    }
    out_dir = ROOT / "benchmarks"
    out_dir.mkdir(exist_ok=True)
    (out_dir / "latest.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    base_path = corpus_dir / "baseline.json"
    base = json.loads(base_path.read_text(encoding="utf-8")) if base_path.exists() else {}
    cur, old = flatten(result), flatten(base)
    regressions = []
    print(f"{'metric':34} {'baseline':>12} {'current':>12} {'delta':>10}")
    for k, v in cur.items():
        if k == "binary" or isinstance(v, dict):
            continue
        b = old.get(k)
        delta = ""
        if isinstance(v, (int, float)) and isinstance(b, (int, float)):
            d = v - b
            delta = f"{d:+.4g}" if d else ""
            if not a.no_gate and k in GATED and d < 0:
                regressions.append(k)
            if not a.no_gate and k in GATED_DOWN and d > 0:
                regressions.append(k)
        print(f"{k:34} {str(b):>12} {str(v):>12} {delta:>10}")
    if cur.get("corpus.schema_invalid"):
        regressions.append("corpus.schema_invalid")
    print(f"\nbinary: {version}; baseline: {base.get('binary', 'none')}")
    if cur.get("corpus.schema_invalid") is None:
        print("schema check skipped: pip install jsonschema to enable it")

    if a.update_baseline:
        base_path.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print("baseline updated")
        return 0
    if regressions:
        print("regressions: " + ", ".join(sorted(set(regressions))))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
