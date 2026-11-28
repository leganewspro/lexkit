# Usage

`parse`, `normalize`, `cite` and `types` read items from a file (`-i`) or standard input and write one JSON object per
line. The input format follows the file extension or `--format lines|csv|jsonl`. `identify` reads JSONL from standard input.

```sh
lexcite parse -i dataset/works.csv --stats > records.jsonl
lexcite normalize -i dataset/works.csv > normalized.jsonl
lexcite cite --title -i dataset/works.csv --index dataset/works.csv > citations.jsonl
lexcite types -i dataset/works.csv > types.jsonl
echo "Loi n° 26/017 du 30 juin 2026 modifiant la loi n°17/001 du 08 février 2017" | lexcite parse
```

## Input

CSV input reads the columns `title`, `id`, `date`, `jurisdiction` and `kind`; rename them with `--title-col`,
`--id-col`, `--date-col`, `--jurisdiction-col` and `--kind-col`. JSONL input takes one object per line:

```json
{"id": "018775ca-…", "title": "KINDO MOUMOUNI C/ Jean Claude MIANET -Arrêt N° 292/2020 du 1er octobre 2020", "jurisdiction": "Cour Commune de Justice et d'Arbitrage", "kind": "case-law", "date": "2020-10-01"}
```

- `date` is copied to `source.csv_date` for audit. It never fills a field (section 1 of the specification).
  `parse --stats` counts the rows where it disagrees with the title.
- `jurisdiction` fills the Jurisdiction of a judicial title that no longer names it (`court` is accepted too). The
  platform drops a held Jurisdiction from the title into the Work metadata, so without it a CCJA decision could not
  reach `sufficient`. The Jurisdiction is then marked
  `inferred`, with no span.
- `kind` (`case-law`) tells the parser to read a judicial title, where `Ordonnance` is an order of a court.

## `parse`

Writes one record of Annotation Specification v1 per title: document type, primary and related acts, reference
numbers, dates, subject, parties, flags and identity sufficiency. Every value carries its `[start, end)` offset in
Unicode code points of the title as stored. Records validate against `schema/annotation.schema.v1.json` and carry
`spec_version` 1.2.0: 1.1 adds the relations `transposes`, `creates` and `suspends`, 1.2 adds seven document types such
as `loi_de_finances`.

## Output version

Each line of `normalize`, `cite` and `identify` carries `schema_version`, now `3`. A reader that finds another value should stop,
since a field it relies on may have changed. A new field does not change the version. `lexcite --version` gives the
release (`lexcite 0.9.0`). `schema/output/` holds a JSON Schema for each line (`normalize.v3`, `cite.v3`, `identify.v3`), and a test checks every
line the binary writes against it, so a consumer can generate its types from them. `parse` records follow the annotation specification and carry
`spec_version` instead.

## `types`

Reads the document form at the opening of a title. Use `--mentions` to find type phrases throughout the text and
`--context normatif` or `--context judiciaire` when the document's category is known. Each schema 1 line includes the
parser version and bundle revision. Each mention includes the original text, half-open code-point offsets and an array of
candidate French taxonomy keys. Several candidates indicate an ambiguous reading.

## `normalize`

For EC08 (`ARRETE ministeriel n° CAB-M/RHE/ASM/257/2026 du 16 Septembre 2026 portant …`), with `id` and `title` added to
each line:

```json
{"family":"administrative","document_type":"arrete_ministeriel","work_type":"ministerial-order",
 "numbers":["CAB-M/RHE/ASM/257/2026"],"case_numbers":[],"date":"2026-09-16","jurisdiction":null,"jurisdiction_name":null,"legal_order":"CD",
 "parties":[],"sufficiency":"sufficient",
 "key":"administrative|ministerial-order|cab-m/rhe/asm/257/2026|2026-09-16|CD",
 "keys":["administrative|ministerial-order|cab-m/rhe/asm/257/2026|2026-09-16|CD"],
 "loose_keys":["administrative|*|cab-m/rhe/asm/257/2026|2026-09-16|CD"],
 "canonical_title":"Arrêté ministériel n° CAB-M/RHE/ASM/257/2026 du 16 septembre 2026 portant cartographie des sites hydroelectriques en RDC",
 "subject":"portant cartographie des sites hydroelectriques en RDC","missing":[]}
```

- `jurisdiction` is the key of the platform Jurisdiction of a decision (`jurisdictions.taxonomy`), read from the
  title or the corpus hint: `CSJ`, `C.S.J.` and `Cour suprême de justice` all give `cour-supreme-de-justice`. It is
  `null` for an act, and for a Jurisdiction the table does not name (« Cour d'appel » with no city), whose name
  stays in `jurisdiction_name`.
- `case_numbers` hold the roll in its short code and the number, with no space: `RC1606`, `RCONST1563`, `ROR585`; chained rolls are joined by a slash (`RP839/RP4719`). A
  roll written out (`Rôle Constitutionnel 1563`) and its abbreviation (`R.Const. 1563`) give the same value, so the case
  number is what indexing and identity keys match on.
- `work_type` is the platform Work Type of the Work: the one the document type names, or the roll a decision opens
  with (`Arrêt R.Const. 1563` gives `constitutional-roll`), as the platform files it.
- `legal_order` is the specification's `jurisdiction`: `CD`, or `OHADA` for a CCJA decision.
- `key` is the identity of section 2: type, numbers (a set for administrative acts), date and legal order; the
  Jurisdiction (its key, or its folded name), number and date for a decision; type, parties and date for an unnumbered agreement. It is `null` when the title is
  `insufficient`. EC02 and EC08 share one key.
- `key` writes its numbers in one form: no spaces, lower case, `/` for a `-` between two digits (`11-002` and `11/002` are one text), sorted as text and
  joined by `+`. A decision is identified by its case number, an unnumbered agreement by its parties, so a key exists where a number and a day would not.
- `keys` lists every key that designates the text: `key`, and for a joint act the key of each of its numbers, so a citation of one number finds it.
- `loose_keys` are the same keys with `*` for the Work Type, for a citation whose type is wrong or too coarse (« loi n° 22/008 » for an ordonnance-loi). A match
  on a loose key is a weaker match: accept it only when one text has the key.
- `canonical_title` rewrites the act's identification where it stands: the document type in sentence case with its
  accents (`ARRETE` → `Arrêté`), `n°` before each number, dates in French words (`du 06/12/2011` → `du 6 décembre
  2011`). Every other word is kept as written, with straight apostrophes and single spaces. A decision whose title
  opens with its parties starts with its identification (`Arrêt n° 057/2022 du 3 mars 2022 - X c/ Y`). A roll is written
  in its short form and never spelled out: `Rôle Civil 1606` and `R.C. 1606` both read `RC 1606`, chained rolls read
  `RP 839 / RP 4719`, and the constitutional roll `RCONST 1563` (also written `R.Const.` or `R. cont.`). The space keeps the number a word of its own for search. A held
  Jurisdiction that opens the title is left out, as the platform stores it on the Work. It is a display form, not an
  identity: offer it to an editor rather than rewriting stored titles.

## `cite`

Finds the acts a text names (a title, a visa, the `État` part of a source line) and the relation it states to each.
Each citation has its span, `role` (`self` for the act a title opens with, `cited` otherwise), the specification's
`document_type`, the platform `work_type`, canonical `numbers`, `date`, `keys`, `loose_keys`, and a `relation` when a phrase
governs it. `keys` are the identity keys the cited act can have in the corpus: its numbers and day with each Work Type the cited type can
designate (the type itself, the types it is a kind of and the finer types) and each legal order; `loose_keys` name no type. Both are empty without a number or
a whole day:

```json
{"span":[57,88],"raw":"loi n°17/001 du 08 février 2017","role":"cited","document_type":"loi","work_type":"law","numbers":["17/001"],
 "date":"2017-02-08","keys":["legislation|law|17/001|2017-02-08|CD","…"],"loose_keys":["legislation|*|17/001|2017-02-08|CD","…"],
 "relation":{"relation_type":"amends","direction":"outgoing","phrase":"modifiant et complétant","phrase_span":[30,53]},
 "resolved_work_id":"018775ca-…"}
```

`relation_type` uses the platform's Relation Types (`amends`, `repeals`, `based-on`, `partially-repeals`…).
`direction` is `outgoing` when this text acts on the cited one and `incoming` when the cited text acts on this one.
With `--index`, `resolved_work_id` is set when exactly one Work has one of the citation's keys; when none has, when exactly one has a loose key.
A citation that fits several Works stays unresolved.

## Dataset

`dataset/` holds an export of the Leganews platform's dev database, made with `scripts/export-dataset.sh` (or
`make dataset`):

| File | Rows | Content |
| --- | --- | --- |
| `works.csv` | 5,306 | `id`, `kind`, `type` (Work Type key), `title`, `date` (`published_on`), `jurisdiction`, `status`, `reference` |
| `work_relations.csv` | 3,436 | `relation`, source and target Work ids and titles |
| `identified_works.csv` | 1,865 | `type`, `numbers`, `date`, `title`, `status`, `fingerprint` |
| `jurisdictions.csv` | 377 | `taxonomy`, `name`, `short_name`, `branch` of the active jurisdictions |
| `work_types.csv` | 111 | `taxonomy`, `name`, `kind`, `active`, `parent` of the Work Types |

The platform rewrites legacy titles before storing them: a held Jurisdiction moves to the `jurisdiction` column and a roll
is spelled out (`Rôle Constitutionnel 1699`). The parser reads both forms.

## Calling it from the platform

The binary reads and writes JSONL, so the API can run it as a process for a batch:

```sh
printf '%s\n' '{"id":"…","title":"…","jurisdiction":"…","kind":"case-law"}' | lexcite normalize --format jsonl
```

`normalize` gives the identity keys and the Work Type key the platform already uses. `cite` gives the
citations of a source line or a visa with platform Relation Types and directions.

## `identify`

Writes the identity of numbers typed by hand, such as an Identified Work. It reads `{"id", "work_type", "numbers", "date"}` lines (`work_type` and `date`
may be null) and writes `{"id", "numbers", "key", "keys", "loose_keys"}`: the numbers in the form a key writes them (in their order, each once), the key when
the Work Type, a number and a whole day are known, every key that designates the text, and its loose keys. Without a Work Type there is no strict key and
the loose keys cover every family a normative act can have. It is the one place that writes the keys of numbers that were typed.
