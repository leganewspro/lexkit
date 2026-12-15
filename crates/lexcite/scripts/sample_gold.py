#!/usr/bin/env python3
"""Draw the calibration gold set of Annotation Specification v1, section 7.

usage: python3 scripts/sample_gold.py [--works $LEXCITE_CORPUS/works.csv] [--bin ../../target/release/lexcite]
                                      [--out $LEXCITE_CORPUS/gold/v1] [--seed 20261111] [--blind 0.10]

Strata (section 7): legislation 90, administrative 100, judicial 70 (CCJA and
Cour constitutionnelle in similar numbers), agreement 40, unnumbered and other
30, hard cases 70. A title goes to the hard-case stratum when the parser flags
it as citing other acts, malformed, OCR-noisy, multi-number, with a date inside
a number, or truncated; the other strata are drawn from what remains. Real
duplicate groups (titles sharing an identity key) are taken whole, two per
stratum at most, before the random fill.

Writes, in --out:
  drafts.jsonl   parser records to confirm or correct (review_status: draft)
  blind.jsonl    titles to annotate with no pre-fill (10%, the anchoring check)
  manifest.json  seed, quotas, counts per stratum, binary version

The strata come from the parser's own reading, so a misread title can land in
the wrong stratum. Annotators fix the record; the stratum stays as drawn.
"""
import argparse
import os
import csv
import json
import random
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

QUOTAS = {
    "legislation": 90,
    "administrative": 100,
    "judicial": 70,
    "agreement": 40,
    "unnumbered_other": 30,
    "hard": 70,
}
HARD_FLAGS = {
    "cites_other_acts",
    "malformed_reference",
    "ocr_noise",
    "multi_number",
    "multi_date",
    "embedded_date_in_number",
    "truncated_title",
}
DUPLICATE_GROUPS_PER_STRATUM = 2


def run(binary, command, works):
    out = subprocess.run([binary, command, "-i", works], check=True, capture_output=True, text=True).stdout
    return [json.loads(line) for line in out.splitlines() if line.strip()]


def stratum(record):
    if HARD_FLAGS & set(record["flags"]):
        return "hard"
    family = record["family"]
    if family in ("legislation", "administrative", "judicial", "agreement"):
        return family
    return "unnumbered_other"


def jurisdiction_of(row):
    j = (row.get("jurisdiction") or "").lower()
    if "commune de justice" in j:
        return "ccja"
    if "constitutionnelle" in j:
        return "constitutional"
    return "other"


def draw(rng, pool, quota, groups):
    """Up to two whole duplicate groups, then a random fill, never above the quota."""
    chosen, seen = [], set()
    multi = [g for g in groups.values() if len(g) > 1 and all(i in pool for i in g)]
    rng.shuffle(multi)
    for g in multi[:DUPLICATE_GROUPS_PER_STRATUM]:
        if len(chosen) + len(g) <= quota:
            chosen.extend(g)
            seen.update(g)
    rest = [i for i in pool if i not in seen]
    rng.shuffle(rest)
    chosen.extend(rest[: quota - len(chosen)])
    return chosen


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--works", default=os.path.join(os.environ.get("LEXCITE_CORPUS", "corpus"), "works.csv"))
    ap.add_argument("--bin", default="../../target/release/lexcite")
    ap.add_argument("--out", default=os.path.join(os.environ.get("LEXCITE_CORPUS", "corpus"), "gold", "v1"))
    ap.add_argument("--seed", type=int, default=20261111)
    ap.add_argument("--blind", type=float, default=0.10)
    a = ap.parse_args()

    rows = list(csv.DictReader(open(a.works, encoding="utf-8")))
    records = run(a.bin, "parse", a.works)
    keys = [n.get("key") for n in run(a.bin, "normalize", a.works)]
    assert len(rows) == len(records) == len(keys), "the parser skipped rows"

    groups = defaultdict(list)
    for i, k in enumerate(keys):
        if k:
            groups[k].append(i)
    group_of = {i: tuple(g) for g in groups.values() for i in g}

    pools = defaultdict(list)
    for i, r in enumerate(records):
        pools[stratum(r)].append(i)

    rng = random.Random(a.seed)
    selected = {}
    for name, quota in QUOTAS.items():
        pool = set(pools[name])
        local_groups = {g: list(g) for g in {group_of[i] for i in pool if i in group_of}}
        if name == "judicial":
            half = quota // 2
            ccja = {i for i in pool if jurisdiction_of(rows[i]) == "ccja"}
            const = {i for i in pool if jurisdiction_of(rows[i]) == "constitutional"}
            picked = draw(rng, ccja, half, local_groups) + draw(rng, const, quota - half, local_groups)
            others = sorted(pool - set(picked))
            rng.shuffle(others)
            picked += others[: quota - len(picked)]
        else:
            picked = draw(rng, pool, quota, local_groups)
        for i in picked:
            selected[i] = name

    order = sorted(selected)
    rng.shuffle(order)
    n_blind = round(len(order) * a.blind)
    blind, drafts = order[:n_blind], order[n_blind:]
    version = subprocess.run([a.bin, "--version"], capture_output=True, text=True).stdout.strip()

    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "drafts.jsonl", "w", encoding="utf-8") as f:
        for n, i in enumerate(sorted(drafts), 1):
            r = dict(records[i])
            r["record_id"] = f"g{n:04d}"
            r["source"] = {**r["source"], "dataset": "leganews-works", "origin": "corpus_row", "row": i + 1}
            r["annotation"] = {
                **r["annotation"],
                "review_status": "draft",
                "notes": f"Pre-filled by {version}. Stratum: {selected[i]}. Work {rows[i]['id']}. "
                "Confirm or correct every value before it joins the gold set.",
            }
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    with open(out / "blind.jsonl", "w", encoding="utf-8") as f:
        for n, i in enumerate(sorted(blind), 1):
            f.write(json.dumps({
                "record_id": f"b{n:04d}",
                "stratum": selected[i],
                "work_id": rows[i]["id"],
                "row": i + 1,
                "title": rows[i]["title"],
                "csv_date": rows[i].get("date") or None,
            }, ensure_ascii=False) + "\n")
    counts = defaultdict(int)
    for i in selected:
        counts[selected[i]] += 1
    manifest = {
        "seed": a.seed,
        "works": a.works,
        "binary": version,
        "quotas": QUOTAS,
        "selected": dict(sorted(counts.items())),
        "drafts": len(drafts),
        "blind": len(blind),
        "duplicate_titles": sum(1 for i in selected if len(groups.get(keys[i], [])) > 1),
    }
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps(manifest, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
