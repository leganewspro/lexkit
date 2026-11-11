# Design

This crate turns DRC legal titles into data the Leganews platform can match on. It answers three questions about a
title or a statement, and keeps them apart because they have different owners and different failure costs.

| Question | Answer | Who decides later |
| --- | --- | --- |
| What does this title say? | `Record` of Annotation Specification v1 | annotators confirm or correct a draft |
| Which act does it name? | `Normalized`: identity key, fingerprint, canonical title | a matcher, with pair labels (spec v1.1) |
| Which acts does this text cite, and how? | `Citation` with a `CitedRelation` | the platform's relation induction |

None of them decides that two titles are the same Work. Section 1 of the specification leaves that to a later step,
and the platform's resolver refuses to guess when several Works fit. `WorkIndex` follows the same rule.

## Two vocabularies

The specification and the platform name the same things differently. The crate keeps both and never mixes them in
one field.

| Concept | Specification (`Record`) | Platform (`Normalized`, `Citation`) |
| --- | --- | --- |
| Kind of act | `document_type.value`, a closed list of 28 values plus `other` | Work Type key: `ministerial-order`, `edict`, `court-order`… |
| What an act does to another | `relations`: `amends`, `completes`, `withdraws`, `extends`… | Relation Type: `amends`, `repeals`, `partially-repeals`, `based-on`… |
| Identity of an unregistered act | `identity.basis` and `identity.sufficiency` | Identified Work fingerprint: sorted numbers and day |

Each entry of `lexicon::NORMATIVE_KINDS` and `lexicon::OPERATORS` carries both names. A record stays valid against the
schema, which refuses unknown properties, because the platform names live in fields that serde skips
(`DocType::work_type`, `Relation::relation_type`). `rapportant` is `withdraws` for the specification and `repeals` for
the platform; `complétant` is `completes` and `amends`.

The operator list adds three relations the specification v1.0 did not have: `transposes` (« portant transposition
de »), `creates` (« portant création de », « instituant ») and `suspends` (« portant suspension de »). The schema
accepts them from spec 1.1.0, which records now carry. `creates` has no platform Relation Type; it stays in
`Relation::relation_type` and the crate does not emit it.

Spec 1.2.0 adds seven document types (`loi_constitutionnelle`, `acte_constitutionnel`, `loi_de_finances`, `edit`,
`decret_presidentiel`, `arrete_prefectoral`, `arrete_municipal`). The kind list also names about forty Work Types the
platform does not hold (`finance-law`, `prefectural-order`, `summary-order`…). Each has a French label and a parent
chain to a type the platform holds (`amending-finance-law` → `finance-law` → `law`), so `WorkIndex` still matches a
citation of a « Loi de finances » against a Work the platform files as `law`.

Where several kinds or operators match at one position, the longest phrase wins, so list order does not matter. A
judicial title reads the judicial list and the judicial kinds of the normative list (« Ordonnance de référé »).

An operator names a relation only when an act follows it. Many operators also open subjects (« portant création du
comité… », « portant prorogation de l'état de siège »). When no act follows, the parser reads the operator's first
word as the subject's introducer, and a subject clause is cut at « et portant … » only when that operator cites an act.

## Modules and their duties

```
text ─┬─ reference ─┐
      ├─ date ──────┼─ acts ─┬─ title ── identity ── index
      └─ lexicon ───┘        │     └── judicial
                             └─ citation ── relation_phrase
```

- `text::Text` holds a title as code points with a folded copy (lower case, no accents) of the same length. Every
  match runs on the folded copy and every span indexes the original, so offsets are the specification's offsets
  without conversion. A decomposed accent (`e` + U+0301) stays one code point in both copies and is ignored when words
  are compared.
- `reference` decides where a number starts and ends, computes `canonical` (NFC, no whitespace, upper case) and labels
  suspect shapes. It never repairs a number (rules G6 and G11).
- `acts` reads one named act: its kind, its identification zone (numbers and dates, rules G2, G3, U5), an operator
  and the related acts after it. The title parser and the citation scanner share it, because a title and a visa
  name an act in the same words.
- `title` is the state machine for one title. It picks the normative or the judicial reading, reads the head, then
  the operator or the subject, then sets flags. `judicial` holds what only a decision title has: a court prefix, a
  decision named after the parties, a roll, the parties.
- `identity` holds the sufficiency rule of section 2 and builds `Normalized`. The fingerprint matches
  `IdentifiedWork::fingerprintOf` exactly, so the platform can look an act up with it.
- `relation_phrase` is the platform's `RelationInductionCatalogue`, rewritten for folded text, plus the passive voice
  of this text's own operations (« … sont abrogées », « est modifié comme suit »). `citation` attaches a phrase to the
  acts after it, under the platform's rules: a finite verb and « Vu » speak about this text, a participle only before
  another text is named, and a phrase after « tel(le)(s) que » describes the text named before it, or, when none is,
  leaves the reach of the phrase before it. A passive phrase acts on the acts named before it in its clause. A scope
  makes an outgoing effect partial only when it is attached to the cited act (« les articles 3 et 4 du Décret »,
  « l'annexe I à l'arrêté »), and an incoming one only when it is a unit of this text before the phrase
  (« Article 13. - Modifié par »).
- `index` resolves a citation by fingerprint, then by Work Type, then gives up. A joint act cited by one of its
  numbers is found through that number.

## Decisions

- **Standard parsing, no regex in the title parser.** The title parser works word by word on the folded copy. Regex
  is used only for the relation phrase catalogue, where porting the platform's patterns one to one is worth more than
  a hand-written matcher, and for Markdown links.
- **A court hint is the one input beside the title.** The platform removed held courts from titles. Without the hint,
  1,662 CCJA decisions and most of the 305 decisions of the Cour constitutionnelle, the Conseil d'État and the Cour de
  cassation would be `partial`. The court is recorded as `inferred` with no span,
  so a reviewer can see it did not come from the text. The corpus date stays audit-only.
- **Judicial sufficiency needs the court.** Section 2 identifies a decision by court, number and date. A title that
  names a decision number without a court is `partial`.
- **A citation needs a number or a day.** « la loi », « le présent arrêté » name no act. The Constitution is kept
  without either, because it is unique.
- **The canonical title rewrites the head only.** The subject is legal wording; the crate tidies its spacing and
  apostrophes and leaves the words alone.

## Calling it from the platform

The binary reads and writes JSONL, so the API can run it as a process for a batch. See
[usage](usage.md#calling-it-from-the-platform).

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
src/bin/lexcite.rs      the command line
schema/                 the specification's JSON Schema
tests/                  EC01 to EC20, gold title and citation records, corpus regressions
scripts/                benchmark.py, compare.py, compare_citations.py, sample_gold.py, export-dataset.sh
gold/v1/                calibration drafts and blind titles to annotate
benchmarks/             baseline.json, the numbers the benchmark compares against
dataset/                export of the platform corpus
```
