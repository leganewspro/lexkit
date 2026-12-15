# Benchmark

Four measures, one command. Build the release binary, then run the benchmark from the repository root:

```sh
cargo build --release
python3 scripts/benchmark.py --corpus "$LEXCITE_CORPUS"
```

The corpus directory is not part of this repository; it holds `works.csv`, `work_relations.csv`, `citations.v1.jsonl`,
`gold/v1/` and `baseline.json`.

It prints each metric beside the saved baseline, writes `benchmarks/latest.json`, and exits with 1 when a quality
metric falls below the baseline or a corpus record breaks the schema. Install `jsonschema` to enable the schema check;
without it the check is skipped and the run says so. After an intended change, save the new numbers:

```sh
python3 scripts/benchmark.py --corpus "$LEXCITE_CORPUS" --update-baseline
```

Save the corpus `baseline.json` with the change that moved it, so the diff shows what the change did.

## What is measured

| Section | Data | Question it answers |
| --- | --- | --- |
| `extraction` | `tests/data/edge_cases.v1.jsonl` and reviewed records of the corpus `gold/v1/` | Does `parse` give the record an annotator would? |
| `citations` | the corpus `citations.v1.jsonl` | Does `cite` find the acts a statement names, and the relation to each? |
| `corpus` | the corpus `works.csv` | How much of the corpus is read, and is every record valid? |
| `relations` | the corpus `works.csv` and `work_relations.csv` | Which cited acts resolve to a Work, and how many platform relations a title also states? |
| `speed` | the corpus `works.csv` | Best of three `parse` runs over the corpus, process start included |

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
LEXCITE_CORPUS=/path/to/corpus python3 scripts/sample_gold.py
```

It writes the corpus `gold/v1/`:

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
   (`blind.annotated.jsonl`), with the same review status rule.

The benchmark reads every record of the corpus `gold/v1/*.jsonl` that is `reviewed` or `adjudicated`, so the extraction score
grows with the annotation. Do not re-run `sample_gold.py` over annotated files: it overwrites `drafts.jsonl` and
`blind.jsonl`.

Agreement between two annotators (Cohen's kappa, section 7) is not computed yet.

## Citation gold set

The corpus `citations.v1.jsonl` holds 58 statements. 42 are drawn from the expression units of the platform's dev
database, in seven categories: simple visas, visas of joint acts, visas with « telle que modifiée », visas of acts
without a number, outgoing statements (« Sont abrogées … »), incoming statements (« Modifié par … ») and statements
with a scope. 16 come from an interministerial arrêté of 30 September 2026 (`decree-visa`, `decree-body`): its visas,
including three international instruments, and the statements that cite the OHADA Uniform Act by name.
Each record lists the citations a reader finds, with span, Work Type, numbers, day and the relation to this text under
the platform's relation induction rules. The records are drafts
checked by Claude; a human must confirm them like any other gold record. Score one run by hand with:

```sh
python3 -c 'import json, os; [print(json.loads(l)["text"]) for l in open(os.environ["LEXCITE_CORPUS"] + "/citations.v1.jsonl")]' \
  | target/release/lexcite cite > pred.jsonl
python3 scripts/compare_citations.py "$LEXCITE_CORPUS/citations.v1.jsonl" pred.jsonl
```

A predicted citation matches a gold one when their spans overlap. The report gives precision, recall and F1 of
detection and the accuracy of each field of the matched pairs, overall and per category, then every difference.

## Baseline

| Metric | Value |
| --- | --- |
| Extraction, gold records exact | 8 of 8 |
| Citations, detection | 68 of 71 found, no extra (precision 1.00, recall 0.96, F1 0.98) |
| Citations, relation, date, numbers, Work Type | 1.00 each on the citations found |
| Corpus, sufficient / partial / insufficient | 4,391 / 628 / 287 |
| Corpus, unparseable | 46 |
| Corpus, subjects clear / ambiguous | 2,749 / 624 |
| Relations, cited acts resolved to a Work | 185 of 650 |
| Relations, platform non-visa relations also stated in a title | 37 of 146 |

The first 42 statements were used to find and fix gaps of the scanner, so their score is not an independent measure.
The arrêté's statements were held out, except its three international instruments, whose dates (after a comma, after
« adoptée », after « signé à … le ») were fixed on them. The three misses are the OHADA Uniform Act cited by name, with
no number or date; finding such acts needs a list of known names. A held-out sample of 25 other statements from the
platform read correctly, apart from « Loi-organique » written with a hyphen, which the kind list does not hold. Grow
the gold set with new statements before reading the score as accuracy.

## Results on the corpus

Measured on the corpus `works.csv` with the release build, which parses the 5,306 titles in about 0.36 s, process start
included.

- Every record validates against `schema/annotation.schema.v1.json`.
- Sufficiency: 4,279 sufficient, 813 partial, 214 insufficient. 55 titles are `unparseable`: bibliographies,
  forms (`MOD. AE`), court boilerplate (`Le Tribunal de Paix … a rendu le jugement suivant`) and titles that open
  with something other than an act.
- 105 rows have a corpus date that differs from the date in the title.
- `normalize` gives 5,092 titles a key. 351 keys are shared by two Works or more. Most of these groups have identical
  titles, and the rest differ by spacing, `n°` or `N°`, or dash style: they look like duplicate Works in the platform
  corpus.
- `cite --title` finds 628 acts cited in titles. 471 carry a number and a day, and 152 resolve to one Work. 107 of the
  resolved pairs are not in `work_relations.csv`, so the platform does not hold them as relations yet. Of the 146
  platform relations that are not visas, 28 are also stated in a title.

## Known gaps

- An operator followed by a scope (« modifiant et complétant certaines dispositions de l'ordonnance-loi 69-058 »,
  « l'article 29 du RIC ») does not reach the act after the scope, so the title gets a primary subject and no related
  act. `cite` handles the scope and returns `partially-amends`.
- Judicial parties are read for `X C/ Y`, `X contre Y` and `X c. Y`. A party list with numbered items
  (`C/ 1) MINISTERE PUBLIC, 2) …`) is kept as one respondent.
- In a title, a date written after the issuer (`Décision n° 009/ARPTC/2022 du Collège de l'Autorité … du 19 avril
  2022`) is not read, so the act has no date. `cite` reads it.
- « Loi-organique » written with a hyphen is not in the kind list.
- An act cited by its name only, with no number or date (« l'Acte uniforme portant organisation des procédures
  simplifiées de recouvrement et des voies d'exécution »), is not a citation.
- `CD-<province>` jurisdictions are never produced; every national or provincial act is `CD`. The specification
  leaves the province codes open (section 8).
- `scheme` is a shape heuristic. A legislative number written with a dash (`11-007`) is `historical`, as the
  specification's table says.
- The relation catalogue keeps the platform's phrases. One platform pattern, `compl[èe]tent?`, never matches
  « complète » alone; this crate uses `complete(?:nt)?`.

## Known gaps from the platform's labelled sample

The platform drew 200 citation findings from 5,306 stored texts and an editor labelled them (typed relation 25 of 40 correct, partial relation 14 of 25, visa 49 of 54,
plain citation 72 of 78). The citations were nearly always right; the relation was wrong in three patterns, which the gold set does not cover yet:

1. **A describing clause on a cited act.** « Vu la Constitution, modifiée par la Loi n° 11/002 », « l'Ordonnance-loi X, ratifiée par la Loi Y »,
   « le Code des douanes, modifié par l'article 18 de la loi de finances 17-005 »: the phrase says what happened to the cited act, not to the text being read, and
   the cited law is not an `amends` or `ratifies` of this text. Without « tel(le) que » the phrase is still a description when it follows a cited act and
   a comma.
2. **A phrase far from the quote.** A visa (« Revu l'Ordonnance n° 20/017 ») or a quote in an exposé des motifs takes the effect of « Sont abrogées » or
   « est supprimé » from elsewhere in the text, so a `repeals` appears on a text that only recalls the act.
3. **The wrong effect on a list of articles.** « modifie et complète les articles 6, 8, 14… de l'ordonnance-loi 10-001 » gives `partially-repeals` through « est supprimé »
   in the next sentence, where `partially-amends` is right.

Each of the 25 wrong relations is a candidate gold record, with the editor's note where one was written.
