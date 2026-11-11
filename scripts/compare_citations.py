#!/usr/bin/env python3
"""Citation benchmark: compare `legal-titles cite` output with gold citation records.

usage: python3 scripts/compare_citations.py GOLD.jsonl PRED.jsonl [--quiet]

Records are matched by text. Inside a record, a predicted citation matches a
gold citation when their spans overlap (each gold citation is matched once,
to the overlapping prediction that starts closest to it). Detection is scored
as precision, recall and F1; each matched pair is then scored field by field:
work_type, numbers, date, relation (type and direction together).
"""
import json
import sys
from collections import defaultdict


def load(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def relation(c):
    r = c.get("relation")
    return None if not r else (r["relation_type"], r["direction"])


def overlaps(a, b):
    return a[0] < b[1] and b[0] < a[1]


def match(gold, pred):
    """Pairs (gold, pred), unmatched gold, unmatched pred."""
    free = list(pred)
    pairs, missed = [], []
    for g in gold:
        cands = [p for p in free if overlaps(g["span"], p["span"])]
        if not cands:
            missed.append(g)
            continue
        p = min(cands, key=lambda p: abs(p["span"][0] - g["span"][0]))
        free.remove(p)
        pairs.append((g, p))
    return pairs, missed, free


FIELDS = {
    "work_type": lambda c: c.get("work_type"),
    "numbers": lambda c: tuple(c.get("numbers") or []),
    "date": lambda c: c.get("date"),
    "relation": relation,
}


def score(gold_records, pred_records):
    """Counts for the whole set and per category, plus the list of differences."""
    pred_by_text = {r["text"]: r for r in pred_records}
    totals = defaultdict(lambda: defaultdict(int))
    diffs = []
    for g in gold_records:
        p = pred_by_text.get(g["text"], {"citations": []})
        pairs, missed, extra = match(g["citations"], p["citations"])
        for bucket in ("all", g.get("category", "-")):
            t = totals[bucket]
            t["gold"] += len(g["citations"])
            t["pred"] += len(pairs) + len(extra)
            t["matched"] += len(pairs)
            for name, get in FIELDS.items():
                t[f"{name}.total"] += len(pairs)
                t[f"{name}.ok"] += sum(1 for a, b in pairs if get(a) == get(b))
        rid = g["record_id"]
        for c in missed:
            diffs.append((rid, "missed", c["raw"], None))
        for c in extra:
            diffs.append((rid, "extra", None, c["raw"]))
        for a, b in pairs:
            for name, get in FIELDS.items():
                if get(a) != get(b):
                    diffs.append((rid, f"{a['raw'][:40]} · {name}", get(a), get(b)))
    return totals, diffs


def summary(t):
    """Precision, recall, F1 and field accuracy of one bucket."""
    p = t["matched"] / t["pred"] if t["pred"] else 0.0
    r = t["matched"] / t["gold"] if t["gold"] else 0.0
    f1 = 2 * p * r / (p + r) if p + r else 0.0
    out = {"gold": t["gold"], "predicted": t["pred"], "precision": round(p, 4), "recall": round(r, 4), "f1": round(f1, 4)}
    for name in FIELDS:
        n = t[f"{name}.total"]
        out[name] = round(t[f"{name}.ok"] / n, 4) if n else None
    return out


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    quiet = "--quiet" in sys.argv
    totals, diffs = score(load(args[0]), load(args[1]))
    print(f"{'bucket':16} {'gold':>5} {'pred':>5} {'prec':>6} {'recall':>6} {'f1':>6} {'type':>6} {'nums':>6} {'date':>6} {'rel':>6}")
    for bucket in ["all"] + sorted(k for k in totals if k != "all"):
        s = summary(totals[bucket])
        cell = lambda v: f"{v:6.2f}" if v is not None else "     -"
        print(
            f"{bucket:16} {s['gold']:5} {s['predicted']:5} {cell(s['precision'])} {cell(s['recall'])} {cell(s['f1'])} "
            f"{cell(s['work_type'])} {cell(s['numbers'])} {cell(s['date'])} {cell(s['relation'])}"
        )
    if diffs and not quiet:
        print("\ndifferences (record, field, gold, predicted):")
        for d in diffs:
            print("  ", *d)
    return 0


if __name__ == "__main__":
    sys.exit(main())
