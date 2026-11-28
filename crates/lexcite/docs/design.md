# Design

This crate turns DRC legal titles into data the Leganews platform can match on. It answers three questions about a
title or a statement, and keeps them apart because they have different owners and different failure costs.

| Question | Answer | Who decides later |
| --- | --- | --- |
| What does this title say? | `Record` of Annotation Specification v1 | annotators confirm or correct a draft |
| Which act does it name? | `Normalized`: identity key, every key that designates it, canonical title | a matcher, with pair labels (spec v1.1) |
| Which acts does this text cite, and how? | `Citation` with a `CitedRelation` | the platform's relation induction |

None of them decides that two titles are the same Work. Section 1 of the specification leaves that to a later step,
and the platform's resolver refuses to guess when several Works fit. `WorkIndex` follows the same rule.

## Glossary

lexcite speaks the platform's language ([domain model](../../../../platform/docs/shared/domain-model.md)) in its code and
in its own outputs (`normalize`, `cite`). The annotation record keeps the specification's field names, because the
schema fixes them; `record.rs` maps them with serde.

| Term | Meaning in lexcite | Specification record |
| --- | --- | --- |
| Work | An act the corpus holds; `WorkIndex` finds the Work a citation names | — |
| Work Kind | `case-law` or `normative-act`. A Work Type declares its kind and `Options::work_kind` can guide a title reading. | — |
| Identity Family | Rules for constructing identity keys and assessing sufficiency (`IdentityFamily`) | `family` |
| Work Type | One row of the shared French catalogue (`lexicon::WorkType`), with its Work Kind and parent | — |
| Type Pattern | An alias pattern for the annotation reader (`lexicon::TypePattern`). It supplies a specification value, Work Type and Identity Family. | `document_type.value` |
| Type Mention | A reading of a type phrase with its source text and coordinates (`record::TypeMention`) | `document_type` |
| Jurisdiction | The court or authority a decision is filed under (`lexicon::Jurisdiction`, 377 held) | `court` |
| Jurisdiction Branch | Constitutional, judicial, administrative or international (`JurisdictionBranch`) | — |
| Legal order | `CD` or `OHADA`, taken from the Jurisdiction Branch (`record::LegalOrder`) | `jurisdiction` |
| Relation Type | What one act does to another, platform key (`repeals`, `based-on`) | `relations` (coarser) |
| Identity keys of an act | The key, a key per number of a joint act, and loose keys without the Work Type | — |
| Subject clause | What a title says the act is about, after « portant » (`record::SubjectClause`); not a platform Subject, which is a topic within a Classification | `subject` |
| Provenance | Where a record comes from: dataset, row, corpus date (`record::Provenance`); not a Work Source, which is a Work's publisher | `source` |
| Citation | An act a text names, with its relation to the text (`citation::Citation`); once resolved to a Work it is what the platform calls a Citation Link | — |
| Citation resolution | Whether a citation found its Work (`index::CitationResolution`); not a Resolution Notice, which is a Work Request email | — |
| Act | Anything a title names, primary or related; a Work once the corpus holds it, an Identified Work before | `acts` |

## Two vocabularies

The annotation specification and Lexcite's catalogues name the same things differently. The crate keeps both and never
mixes them in one field.

| Concept | Specification (`Record`) | Catalogues (`Normalized`, `Citation`) |
| --- | --- | --- |
| Type of act | `document_type.value`, a closed list of 28 values plus `other` | Work Type key: `arrete-ministeriel`, `edit`, `ordonnance-juridictionnelle`… |
| What an act does to another | `relations`: `amends`, `completes`, `withdraws`, `extends`… | Relation Type: `amends`, `repeals`, `partially-repeals`, `based-on`… |
| Identity of an unregistered act | `identity.basis` and `identity.sufficiency` | `identify`: keys of numbers typed by hand |

Each document type annotation in `aliases.toml` and each title operator in `title_operators.toml` carries both names. A record stays valid against the
schema, which refuses unknown properties, because the catalogue keys live in fields that serde skips
(`DocType::work_type`, `Relation::relation_type`). `rapportant` is `withdraws` for the specification and `repeals` as
a Relation Type; `complétant` is `completes` and `amends`.

The operator list adds three relations the specification v1.0 did not have: `transposes` (« portant transposition
de »), `creates` (« portant création de », « instituant ») and `suspends` (« portant suspension de »). The schema
accepts them from spec 1.1.0, which records now carry. `creates` has no Relation Type; it stays in
`Relation::relation_type` and the crate does not emit it.

Spec 1.2.0 adds seven document types (`loi_constitutionnelle`, `acte_constitutionnel`, `loi_de_finances`, `edit`,
`decret_presidentiel`, `arrete_prefectoral`, `arrete_municipal`). Every Work Type a document
type names is in Lexcite's French catalogue (`data/lexicon/types.toml`). A finer type has a parent
(`loi-de-finances-rectificative` → `loi-de-finances` → `loi`), so `WorkIndex` still matches a citation of a « Loi de finances »
against a Work filed as `loi` before the finer type existed.

The Work Type of a decision is its roll when the title opens with one (« Arrêt R.Const. 1563 »
is a `role-constitutionnel`, « Rôle Administratif 319/95 – Acte de Notification » an `acte-de-procedure`). The record's
document type stays what the title says (`arret`); `normalize` gives the roll's Work Type (`title/work_type.rs`).

Where several kinds or operators match at one position, the longest phrase wins, so list order does not matter. A
judicial title reads the judicial list and the judicial kinds of the normative list (« Ordonnance de référé »).

An operator names a relation only when an act follows it. Many operators also open subjects (« portant création du
comité… », « portant prorogation de l'état de siège »). When no act follows, the parser reads the operator's first
word as the subject's introducer, and a subject clause is cut at « et portant … » only when that operator cites an act.

## Modules and their duties

Each module answers one question about a text. Lower modules never call higher ones.

```
text ── lexicon ── record ── reading ─┬─ title ─── identity ─── index
                                      └─ citation ──────────────┘
```

| Module | Role | Owns |
| --- | --- | --- |
| `text` | Information holder | `Text`: a title as code points with a folded copy of the same length; folding; folded tokens |
| `lexicon` | Information holder | The closed word lists, one file each, and the tests that check them (see [lexicon](lexicon.md)) |
| `record` | Information holder | The records of the specification and their JSON; `Flag`, `IdentityField`, `ActIds` |
| `reading` | Service providers | Recognisers for one piece at a position: `date`, `reference`, `kind`, `zone`, `operator`, `name`, `judicial`, `jurisdiction` |
| `title` | Coordinator | `parse_title` over `Head`, `Tail`, `agreement` and `Flags` |
| `identity` | Service provider | `assess` (sufficiency of section 2), the identity keys, the canonical title |
| `citation` | Coordinator | `scan` over `finder`, `phrases`, `governance` and `scope` |
| `index` | Information holder | `WorkIndex`: which known Work a citation names |

- `text::Text` holds a title as code points with a folded copy (lower case, no accents) of the same length. Every
  match runs on the folded copy and every span indexes the original, so offsets are the specification's offsets
  without conversion. A decomposed accent (`e` + U+0301) stays one code point in both copies and is ignored when words
  are compared.
- `reading` knows French legal writing and nothing about what a piece means to the text around it. `reference` decides
  where a number starts and ends, computes `canonical` (NFC, no whitespace, upper case) and labels suspect shapes; it
  never repairs a number (rules G6 and G11). `zone` reads an act's numbers and dates (rules G2, G3, U5). `operator`
  reads an operator and the acts after it. `name` reads the name of an instrument and the date after it. `jurisdiction` reads the Jurisdiction that opens a title or comes as a hint, and resolves its name to the platform
jurisdiction it designates, word by word and ignoring punctuation, or by its abbreviation when written in capitals. The title
  parser and the citation finder are both built from these readers, because a title and a visa name an act in the
  same words.
- `title::parse_title` coordinates one title. `Head` reads the Jurisdiction and the primary act, normative or judicial.
  `Tail` reads what follows: an avenant's parent contract, a decision's description, or an operator with its related
  acts and the subject. `agreement` reads the parties of an agreement and `Flags` the structural flags. Act ids come
  from `ActIds`, so no step counts by hand.
- `identity` holds the sufficiency rule of section 2, taking an `Evidence` of what a title offers, and builds
  `Normalized`. The keys are the only identity the platform stores: the numbers are written in one form, so the platform looks an act up with an
  indexed query and keeps no rule of its own. `identify` gives the same keys to numbers typed by hand, and a citation gets the keys its act can have, with
  each Work Type its type can designate, so no type tree is needed outside lexcite.
- `citation::scan` coordinates one statement. `finder` finds the acts it names, by a kind word or a Markdown link.
  `phrases` is the platform's `RelationInductionCatalogue`, rewritten for folded text, plus the passive voice of this
  text's own operations (« … sont abrogées », « est modifié comme suit »). `governance` decides which phrase speaks
  about which act, under the platform's rules: a finite verb and « Vu » speak about this text, a participle only
  before another text is named, and a phrase after « tel(le)(s) que » describes the text named before it, or, when
  none is, leaves the reach of the phrase before it. A passive phrase acts on the acts named before it in its clause.
  `scope` decides whether an effect is partial: an outgoing effect when the scope is attached to the cited act (« les
  articles 3 et 4 du Décret », « l'annexe I à l'arrêté »), an incoming one when the scope is a unit of this text
  before the phrase (« Article 13. - Modifié par »).
- `index` resolves a citation by its keys, then by its loose keys when none matches and exactly one Work has one, then gives up. A joint act cited by one
  of its numbers is found through that number's key.

## Decisions

- **Standard parsing, no regex in the title parser.** The title parser works word by word on the folded copy. Regex
  is used only for the relation phrase catalogue, where porting the platform's patterns one to one is worth more than
  a hand-written matcher, and for Markdown links.
- **A Jurisdiction hint is the one input beside the title.** The platform removed held Jurisdictions from titles. Without the hint,
  1,662 CCJA decisions and most of the 305 decisions of the Cour constitutionnelle, the Conseil d'État and the Cour de
  cassation would be `partial`. The Jurisdiction is recorded as `inferred` with no span,
  so a reviewer can see it did not come from the text. The corpus date stays audit-only.
- **Judicial sufficiency needs the Jurisdiction.** Section 2 identifies a decision by court, number and date. A title
  that names a decision number without its Jurisdiction is `partial`.
- **A citation needs a number or a day.** « la loi », « le présent arrêté » name no act. The Constitution is kept
  without either, because it is unique.
- **The canonical title rewrites the act's identification in place and keeps every other word.** Its type, numbers
  and dates take one form where they stand; the subject, a description, another act's name and the title's own type
  words (« Note de service », « Arrêté conjoint ») stay. A decision named after its parties gets its identification
  first. Only a held Jurisdiction opening the title is left out, because the platform keeps it on the Work.

## Extending the lexicon

The lists are static Rust data with tests, not a configuration file: every change so far was made by a developer at
design time, and nothing varies by deployment. See [lexicon](lexicon.md).

## Calling it from the platform

The binary reads and writes JSONL, so the API can run it as a process for a batch. See
[usage](usage.md#calling-it-from-the-platform).

## Layout

```
src/text/               Text, folding, folded tokens
src/lexicon/            one file per word list: kinds, operators, words, scope, jurisdiction names, jurisdictions (generated), rolls, calendar, work types (generated)
src/record.rs           the records of the specification, Flag, IdentityField, ActIds
src/reading/            date, reference, kind, zone, operator, name, judicial
src/title/              parse_title: head, tail, agreement, flags
src/identity/           sufficiency, key (identity keys), canonical (canonical title)
src/citation/           scan: finder, phrases, governance, scope
src/index.rs            WorkIndex
src/bin/lexcite/        the command line: main (commands), input (lines, CSV, JSONL), stats
schema/                 the specification's JSON Schema
tests/                  EC01 to EC20, gold title and citation records, corpus regressions
scripts/                benchmark.py, compare.py, compare_citations.py, sample_gold.py, export-dataset.sh
gold/v1/                calibration drafts and blind titles to annotate
benchmarks/             baseline.json, the numbers the benchmark compares against
dataset/                export of the platform corpus
```
