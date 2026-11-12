#!/usr/bin/env python3
"""Extraction benchmark: compare parser output with gold records, field by field.

usage: python3 scripts/compare.py GOLD.jsonl PRED.jsonl [--schema schema/annotation.schema.v1.json]

Records are matched by title. Notes, annotation metadata and source are ignored.
Validation against the schema runs only if the `jsonschema` package is installed.
"""
import json
import sys
from collections import defaultdict


def load(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(l) for l in f if l.strip()]


def mention(m):
    if m is None:
        return None
    return (tuple(m["span"]) if m.get("span") else None, m.get("status"))


def act_fields(a):
    out = {
        "role": a["role"],
        "relations": tuple(sorted(a.get("relations", []))),
        "relation_span": tuple(a["relation_span"]) if a.get("relation_span") else None,
        "type.value": a["document_type"].get("value"),
        "type.span": mention(a["document_type"]),
        "date.iso": a["date"].get("iso"),
        "date.span": mention(a["date"]),
        "refs.count": len(a["references"]),
    }
    for i, r in enumerate(a["references"]):
        out[f"ref{i}.span"] = mention(r)
        out[f"ref{i}.canonical"] = r.get("canonical")
        out[f"ref{i}.kind"] = r.get("kind")
        out[f"ref{i}.scheme"] = r.get("scheme")
        out[f"ref{i}.date"] = r["date"].get("iso") if r.get("date") else None
    return out


def fields(rec):
    out = {
        "family": rec["family"],
        "jurisdiction": rec["jurisdiction"].get("value"),
        "acts.count": len(rec["acts"]),
        "subject.span": mention(rec.get("subject")),
        "subject.applies_to": (rec.get("subject") or {}).get("applies_to"),
        "flags": tuple(sorted(rec["flags"])),
        "identity.basis": tuple(sorted(rec["identity"]["basis"])),
        "identity.sufficiency": rec["identity"]["sufficiency"],
    }
    for i, a in enumerate(rec["acts"]):
        for k, v in act_fields(a).items():
            out[f"a{i + 1}.{k}"] = v
    return out


def group(key):
    """Report bucket for a field key."""
    if key[0] == "a" and key[1].isdigit():
        role = "primary" if key.startswith("a1.") else "related"
        name = key.split(".", 1)[1]
        name = name.split(".")[0] if name.startswith("ref") else name
        name = "ref" if name.startswith("ref") and name != "refs" else name
        return f"{role}.{name}"
    return key


def main():
    args = sys.argv[1:]
    schema_path = None
    if "--schema" in args:
        i = args.index("--schema")
        schema_path = args[i + 1]
        del args[i:i + 2]
    gold = {r["title"]: r for r in load(args[0])}
    pred = {r["title"]: r for r in load(args[1])}

    if schema_path:
        try:
            from jsonschema import Draft202012Validator
            v = Draft202012Validator(json.load(open(schema_path, encoding="utf-8")))
            bad = [r["record_id"] for r in pred.values() if not v.is_valid(r)]
            print(f"schema: {len(pred) - len(bad)}/{len(pred)} predictions valid" + (f", invalid: {bad}" if bad else ""))
        except ImportError:
            print("schema: skipped (pip install jsonschema to enable)")

    hits, totals = defaultdict(int), defaultdict(int)
    exact = 0
    diffs = []
    for title, g in gold.items():
        p = pred.get(title)
        if p is None:
            diffs.append((g["record_id"], "missing", None, None))
            continue
        gf, pf = fields(g), fields(p)
        ok = True
        for k in sorted(set(gf) | set(pf)):
            b = group(k)
            totals[b] += 1
            if gf.get(k) == pf.get(k):
                hits[b] += 1
            else:
                ok = False
                diffs.append((g["record_id"], k, gf.get(k), pf.get(k)))
        exact += ok

    print(f"records fully correct: {exact}/{len(gold)}")
    print(f"{'field':32} {'correct':>9}")
    for b in sorted(totals):
        print(f"{b:32} {hits[b]:>4}/{totals[b]:<4}")
    if diffs:
        print("\ndifferences (record, field, gold, predicted):")
        for d in diffs:
            print("  ", *d)
    return 0 if exact == len(gold) else 1


if __name__ == "__main__":
    sys.exit(main())
