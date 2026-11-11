# Benchmark

Four measures, one command. Build the release binary, then run the benchmark from the repository root:

```sh
cargo build --release
python3 scripts/benchmark.py
```

It prints each metric beside the saved baseline, writes `benchmarks/latest.json`, and exits with 1 when a quality
metric falls below the baseline or a corpus record breaks the schema. Install `jsonschema` to enable the schema check;
without it the check is skipped and the run says so. After an intended change, save the new numbers:

```sh
python3 scripts/benchmark.py --update-baseline
```

Commit `benchmarks/baseline.json` with the change that moved it, so the diff shows what the change did.

## What is measured

| Section | Data | Question it answers |
| --- | --- | --- |
| `extraction` | `tests/data/edge_cases.v1.jsonl` and reviewed records of `gold/v1/` | Does `parse` give the record an annotator would? |
| `citations` | `tests/data/citations.v1.jsonl` | Does `cite` find the acts a statement names, and the relation to each? |
| `corpus` | `dataset/works.csv` | How much of the corpus is read, and is every record valid? |
| `relations` | `dataset/works.csv`, `dataset/work_relations.csv` | Which cited acts resolve to a Work, and how many platform relations a title also states? |
| `speed` | `dataset/works.csv` | Best of three `parse` runs over the corpus, process start included |

Only `extraction` and `citations` compare with hand-checked answers. `corpus` and `relations` have no ground truth:
they catch regressions and show where to work next, not whether a value is right.

The gate covers extraction exactness and field accuracy, citation F1 and field accuracy, the number of sufficient
titles and resolved citations (must not fall), and schema-invalid, unparseable and insufficient titles and ambiguous
subjects (must not rise).
Speed is reported, never gated.

## Extraction gold set

`tests/data/edge_cases.v1.jsonl` holds the eight complete edge cases of the specification. The calibration set of
section 7 is drawn by:

```sh
python3 scripts/sample_gold.py
```

It writes `gold/v1/`:

- `drafts.jsonl`: 360 parser records, `review_status: draft`, with the stratum and the Work id in `annotation.notes`.
- `blind.jsonl`: 40 titles (10%) with no pre-fill, the anchoring check of section 7.
- `manifest.json`: the seed, the quotas, the counts and the binary that pre-filled the drafts.

The strata follow section 7: legislation 90, administrative 100, judicial 70 (CCJA and Cour constitutionnelle in equal
numbers), agreement 40, unnumbered and other 30, hard cases 70. A title is a hard case when the parser flags it as
citing other acts, malformed, OCR-noisy, multi-number, multi-date, with a date inside a number, or truncated. Up to two
duplicate groups per stratum are taken whole. The strata come from the parser's own reading, so a misread title can
sit in the wrong stratum; the record is corrected, the stratum stays as drawn. The same seed draws the same set.

To annotate:

1. Correct each record of `drafts.jsonl` against the guidelines of section 5, field by field.
2. Set `annotation.review_status` to `reviewed`, or `adjudicated` after a second decision, and replace the notes with
   the reason for any non-obvious choice.
3. Annotate the titles of `blind.jsonl` from scratch, in a new file of full records in the same directory
   (`gold/v1/blind.annotated.jsonl`), with the same review status rule.

The benchmark reads every record of `gold/v1/*.jsonl` that is `reviewed` or `adjudicated`, so the extraction score
grows with the annotation. Do not re-run `sample_gold.py` over annotated files: it overwrites `drafts.jsonl` and
`blind.jsonl`.

Agreement between two annotators (Cohen's kappa, section 7) is not computed yet.

## Citation gold set

`tests/data/citations.v1.jsonl` holds 42 statements drawn from the expression units of the platform's dev database,
in seven categories: simple visas, visas of joint acts, visas with « telle que modifiée », visas of acts without a
number, outgoing statements (« Sont abrogées … »), incoming statements (« Modifié par … ») and statements with a scope.
Each record lists the citations a reader finds, with span, Work Type, numbers, day and the relation to this text under
the platform's [relation induction](../../platform/docs/api/relation-induction.md) rules. The records are drafts
checked by Claude; a human must confirm them like any other gold record. Score one run by hand with:

```sh
python3 -c 'import json; [print(json.loads(l)["text"]) for l in open("tests/data/citations.v1.jsonl")]' \
  | target/release/legal-titles cite > pred.jsonl
python3 scripts/compare_citations.py tests/data/citations.v1.jsonl pred.jsonl
```

A predicted citation matches a gold one when their spans overlap. The report gives precision, recall and F1 of
detection and the accuracy of each field of the matched pairs, overall and per category, then every difference.

## Baseline (legal-titles 0.4.0)

| Metric | Value |
| --- | --- |
| Extraction, gold records exact | 8 of 8 |
| Citations, detection F1 | 0.98 (precision 1.00, recall 0.96) |
| Citations, relation accuracy | 0.80 |
| Citations, date accuracy | 0.94 |
| Corpus, sufficient / partial / insufficient | 4,279 / 813 / 214 |
| Corpus, unparseable | 55 |
| Corpus, subjects clear / ambiguous | 2,666 / 719 |
| Relations, cited acts resolved to a Work | 150 of 582 |
| Relations, platform non-visa relations also stated in a title | 28 of 146 |

The citation misses are known gaps of the scanner:

- plural kinds (« les Arrêtés interministériels n° … ») are not read;
- a date after the name of an act (« la Convention du caissier de l'État du 20 janvier 2004 ») is not read;
- passive operative phrases (« … sont abrogées », « est modifié comme suit ») are not in the relation catalogue;
- « tel que modifié » before any named act is read as this text amending the act;
- for an incoming phrase, the scope is looked for after the phrase instead of before it, so « Modifié par l'article 1er
  de la Loi … » comes out partial.
