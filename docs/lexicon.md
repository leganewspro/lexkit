# Extending the lexicon

The words lexcite recognises live in `src/lexicon/`, one plain Rust list per file. Adding a word is adding a line;
the tests check every list, and the benchmark shows what the change did to the corpus.

| File | List | What an entry says |
| --- | --- | --- |
| `types.rs` | `NORMATIVE_TYPES`, `JUDICIAL_TYPES`, `ABBREVIATED_TYPES` | words of a document type, its specification value, its platform Work Type, its family |
| `operators.rs` | `OPERATORS`, `PLATFORM_RELATION_TYPES` | words of an operator, its specification relation, its platform Relation Type; the platform's 12 Relation Types |
| `words.rs` | `INTRODUCERS`, `DETERMINERS`, `NAME_STOPS`, `NAME_DESCRIBERS`, `MAKING`, `COMMON_NOUN_TYPES` | words that open a subject, or end or extend the name of an act; Work Types whose word is also a common noun |
| `scope.rs` | `SCOPE_WORDS` | nouns naming a part of a text, and adverbs restricting an effect |
| `jurisdiction_names.rs` | `JURISDICTION_OPENINGS`, `JURISDICTION_ALIASES` | how a Jurisdiction's name opens a title, and other ways titles write a held Jurisdiction (`lccja`) |
| `jurisdictions.rs` | `PLATFORM_JURISDICTIONS` | the platform's 377 Jurisdictions: key, name, folded words, abbreviation, Jurisdiction Branch |
| `rolls.rs` | `ROLLS` | the roll abbreviations of a court (`R.Const.`, `ROR`) and the Work Type each files a decision under; the short code is the canonical form of a roll |
| `calendar.rs` | `MONTHS`, `MONTH_NAMES` | month names and abbreviations |
| `work_types.rs` | `PLATFORM_WORK_TYPES` | the platform's 111 Work Types: key, French name, Work Kind, parent |

`jurisdictions.rs` and `work_types.rs` are generated: they mirror the platform's `jurisdictions` and `work_types`
tables. When the platform adds or renames one, run `make dataset` (export, then `scripts/gen_jurisdictions.py` and
`scripts/gen_work_types.py`), and commit the CSV files with the regenerated lists. Do not edit them by hand.

The Work Types belong to the platform and lexcite alike. A new Work Type starts in the platform: add its row (key,
French name, Work Kind, active, parent) to `api/config/migrations/seeds/work_types.csv`, generate a migration that
inserts it into existing databases, run it, then `make dataset` here.

The relation phrases of citation detection (« abrogé par », « Vu ») are regular expressions, so they stay with their
matcher in `src/citation/phrases.rs`.

## Add an entry

1. Write it folded: lower case, no accents, the words as a list (`&["arrete", "municipal"]`). The parser compares
   folded words, so `Arrêté Municipal` and `ARRETE municipal` both match.
2. Put it in any order. Where several entries match at one position, the longest wins, so `loi de finances
   rectificative` is never read as `loi de finances`. A plural (`arretes municipaux`) needs no entry when it only
   adds an `s`.
3. Name a Work Type the platform holds. For a new one, add it to the platform first (see above).
4. Run `cargo test`. The lexicon tests fail when:
   - a specification value is not in the schema (`document_type`, `relations`); add it to the schema and raise the
     minor version of the specification, as `CHANGELOG.md` did for 1.1.0 and 1.2.0;
   - a document type names a Work Type the platform does not hold, or a judicial document type a Work Type that is
     not case law;
   - an operator, or a relation phrase of citation detection, names a Relation Type the platform does not hold;
   - an entry is not folded, or is listed twice.
5. Run `make benchmark` and read the corpus numbers that moved. Add a test in `tests/edge_cases.rs` for the title that
   prompted the entry. Run `make baseline` when the change is intended.

## Why not a configuration file

Every change to these lists so far was made by a developer at design time, and nothing varies by deployment or while
the binary runs. A file read at start-up would add a loader, a format and a second place to look, and the tests above
would still be needed. If the platform ever needs to change the lists without a rebuild, the lists are already plain
data, so moving them to a file is a contained change.
