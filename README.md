# lexcite

`lexcite` (law + citation) is a Rust library and command-line tool for the titles of DRC legal acts. It does three things:

- `parse` reads a title into a record of **Annotation Specification v1** (records carry `spec_version` 1.2.0: 1.1 adds
  the relations `transposes`, `creates` and `suspends`, 1.2 adds seven document types such as `loi_de_finances`): document type, primary and related acts,
  reference numbers, dates, subject, parties, flags and identity sufficiency. Every value carries its `[start, end)`
  offset in Unicode code points of the title as stored.
- `normalize` reduces a title to what identifies its act: a family-specific identity key, the fingerprint the
  Leganews platform gives an Identified Work, and a canonical title.
- `cite` finds the acts a text names (a title, a visa, the `État` part of a source line) and the relation it states
  to each one, and can resolve each citation to a known Work.

It is meant to run beside the Leganews platform, which can pipe titles through the binary as JSONL. The vocabulary
follows the platform's [domain model](../platform/docs/shared/domain-model.md), its
[Work Type parsing](../platform/docs/api/work-type-parsing.md) and its [relation induction](../platform/docs/api/relation-induction.md).
See [docs/design.md](docs/design.md) for how the pieces fit.

## Build and test

Needs Rust 1.82 or later.

```sh
cargo test
cargo build --release
```

`cargo test` runs the unit tests, the edge cases EC01 to EC20 of the specification, and a field-by-field comparison of
the parser with the eight gold records in `tests/data/edge_cases.v1.jsonl`.

## Command line

Each command reads items from a file (`-i`) or standard input and writes one JSON object per line. The input format
follows the file extension, or `--format lines|csv|jsonl`.

```sh
lexcite parse -i dataset/works.csv --stats > records.jsonl
lexcite normalize -i dataset/works.csv > normalized.jsonl
lexcite cite --title -i dataset/works.csv --index dataset/works.csv > citations.jsonl
echo "Loi n° 26/017 du 30 juin 2026 modifiant la loi n°17/001 du 08 février 2017" | lexcite parse
```

CSV input reads the columns `title`, `id`, `date`, `jurisdiction` and `kind`; rename them with `--title-col`,
`--id-col`, `--date-col`, `--court-col` and `--kind-col`. JSONL input takes one object per line:

```json
{"id": "018775ca-…", "title": "KINDO MOUMOUNI C/ Jean Claude MIANET -Arrêt N° 292/2020 du 1er octobre 2020", "court": "Cour Commune de Justice et d'Arbitrage", "kind": "case-law", "date": "2020-10-01"}
```

- `date` is copied to `source.csv_date` for audit. It never fills a field (section 1 of the specification).
  `parse --stats` counts the rows where it disagrees with the title.
- `court` fills the court of a judicial title that no longer names it. The platform drops a held court from the title
  into the Work metadata, so without it a CCJA decision could not reach `sufficient`. The court is then marked
  `inferred`, with no span.
- `kind` (`case-law`) tells the parser to read a judicial title, where `Ordonnance` is an order of a court.

### What `normalize` returns

For EC08 (`ARRETE ministeriel n° CAB-M/RHE/ASM/257/2026 du 16 Septembre 2026 portant …`), with `id` and `title` added to
each line:

```json
{"family":"administrative","document_type":"arrete_ministeriel","work_type":"ministerial-order",
 "numbers":["CAB-M/RHE/ASM/257/2026"],"case_numbers":[],"date":"2026-09-16","court":null,"jurisdiction":"CD",
 "parties":[],"sufficiency":"sufficient",
 "key":"administrative|ministerial-order|CAB-M/RHE/ASM/257/2026|2026-09-16|CD",
 "fingerprint":"cab-m/rhe/asm/257/2026|2026-09-16",
 "canonical_title":"Arrêté ministériel n° CAB-M/RHE/ASM/257/2026 du 16 septembre 2026 portant cartographie des sites hydroelectriques en RDC"}
```

- `key` is the identity of section 2: type, numbers (a set for administrative acts), date and jurisdiction; court,
  number and date for a decision; type, parties and date for an unnumbered agreement. It is `null` when the title is
  `insufficient`. EC02 and EC08 share one key.
- `fingerprint` is the value `IdentifiedWork::fingerprintOf` computes: numbers without spaces, lower-cased and sorted,
  joined by `+`, then `|` and the day. It is `null` without a number or a day.
- `canonical_title` rewrites only the head (type label, `n°`, numbers, French date). The rest of the title is kept as
  written, with straight apostrophes and single spaces. It is a display form, not an identity.

### What `cite` returns

Each citation has its span, `role` (`self` for the act a title opens with, `cited` otherwise), the specification's
`document_type`, the platform `work_type`, canonical `numbers`, `date`, `fingerprint`, and a `relation` when a phrase
governs it:

```json
{"span":[57,88],"raw":"loi n°17/001 du 08 février 2017","role":"cited","document_type":"loi","work_type":"law","numbers":["17/001"],
 "date":"2017-02-08","fingerprint":"17/001|2017-02-08",
 "relation":{"relation_type":"amends","direction":"outgoing","phrase":"modifiant et complétant","phrase_span":[30,53]},
 "resolved_work_id":"018775ca-…"}
```

`relation_type` uses the platform's Relation Types (`amends`, `repeals`, `based-on`, `partially-repeals`…).
`direction` is `outgoing` when this text acts on the cited one and `incoming` when the cited text acts on this one.
With `--index`, `resolved_work_id` is set when exactly one Work matches the numbers and day, after the Work Type
separates candidates. A citation that fits several Works stays unresolved.

## Dataset

`dataset/` holds an export of the platform's dev database, made with `scripts/export-dataset.sh`:

| File | Rows | Content |
| --- | --- | --- |
| `works.csv` | 5,306 | `id`, `kind`, `type` (Work Type key), `title`, `date` (`published_on`), `jurisdiction`, `status`, `reference` |
| `work_relations.csv` | 3,436 | `relation`, source and target Work ids and titles |
| `identified_works.csv` | 1,865 | `type`, `numbers`, `date`, `title`, `status`, `fingerprint` |

The platform rewrites legacy titles before storing them (see its Work Type parsing guide): a held court moves to the
`jurisdiction` column and a roll is spelled out (`Rôle Constitutionnel 1699`). The parser reads both forms.

## Results on the dataset

Measured on `works.csv` with the release build, which parses the 5,306 titles in about 0.15 s.

- Every record validates against `schema/annotation.schema.v1.json`.
- Sufficiency: 4,279 sufficient, 813 partial, 214 insufficient. 55 titles are `unparseable`: bibliographies,
  forms (`MOD. AE`), court boilerplate (`Le Tribunal de Paix … a rendu le jugement suivant`) and titles that open
  with something other than an act.
- 103 rows have a corpus date that differs from the date in the title.
- `normalize` gives 5,069 titles a key. 350 keys are shared by two Works or more (813 Works): 196 of these groups
  have identical titles, and the rest differ by spacing, `n°` or `N°`, or dash style. They look like duplicate Works
  in the platform corpus.
- `cite --title` finds 582 acts cited in titles. 463 carry a number and a day, and 150 resolve to one Work. 105 of the
  resolved pairs are not in `work_relations.csv`, so the platform does not yet hold them as relations. Of the 146
  platform relations that are not visas, 28 are also stated in a title.

## Benchmark

```sh
cargo build --release
python3 scripts/benchmark.py
```

It scores extraction against gold title records, citation detection against gold statements, and reads the whole
corpus, then compares every number with `benchmarks/baseline.json` and fails on a regression. `scripts/sample_gold.py`
draws the 400-title calibration set of the specification into `gold/v1/` for annotators. See
[docs/benchmark.md](docs/benchmark.md) for what each metric means, how to annotate, and the current baseline.

## Known gaps

- An operator followed by a scope (« modifiant et complétant certaines dispositions de l'ordonnance-loi 69-058 »,
  « l'article 29 du RIC ») does not reach the act after the scope, so the title gets a primary subject and no related
  act. `cite` handles the scope and returns `partially-amends`.
- Judicial parties are read for `X C/ Y`, `X contre Y` and `X c. Y`. A party list with numbered items
  (`C/ 1) MINISTERE PUBLIC, 2) …`) is kept as one respondent.
- A date written after the issuer (`Décision n° 009/ARPTC/2022 du Collège de l'Autorité … du 19 avril 2022`) is not
  read, so the act has no date.
- `CD-<province>` jurisdictions are never produced; every national or provincial act is `CD`. The specification
  leaves the province codes open (section 8).
- `scheme` is a shape heuristic. A legislative number written with a dash (`11-007`) is `historical`, as the
  specification's table says.
- The relation catalogue keeps the platform's phrases. One platform pattern, `compl[èe]tent?`, never matches
  « complète » alone; this crate uses `complete(?:nt)?`.

## Layout

```
src/text.rs             code-point text with an aligned folded copy
src/lexicon.rs          document kinds (spec value + platform Work Type), operators, introducers, courts, months
src/reference.rs        n° prefixes, number boundaries, canonical form, schemes, OCR suspicion, case numbers
src/date.rs             French dates
src/acts.rs             reading one named act: kind, numbers, dates, operators, related acts
src/judicial.rs         courts, decisions after parties, parties
src/title.rs            the title parser (rules G1 to G12)
src/identity.rs         sufficiency, identity key, platform fingerprint, canonical title
src/relation_phrase.rs  relation phrases (the platform's RelationInductionCatalogue)
src/citation.rs         citation detection in free text
src/index.rs            resolving citations to Works
src/bin/lexcite.rs the command line
schema/                 the specification's JSON Schema
tests/                  EC01 to EC20, gold title and citation records, corpus regressions
scripts/                benchmark.py, compare.py, compare_citations.py, sample_gold.py, export-dataset.sh
gold/v1/                calibration drafts and blind titles to annotate
benchmarks/             baseline.json, the numbers the benchmark compares against
dataset/                export of the platform corpus
```
