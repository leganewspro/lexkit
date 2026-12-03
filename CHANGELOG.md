# Changelog

Every crate of the workspace has one version, and one release publishes every tool (see [docs/release.md](docs/release.md)).

## Unreleased

- `lextree toc` reads more headings of the Congolese codes:
  - a « § » Paragraphe that follows the end of a sentence in the middle of a line, as in « …prononcée. §5. De la
    confiscation spéciale. », where lines were joined; « l'article 5 §2 » stays a reference;
  - ordinals written without accents or past ten, such as « LIVRE DEUXIEME », « Titre PREMIERE » or « Chapitre
    onzième »; the capital lines below such a heading are still read as its title;
  - article numbers with one letter, « Article 150 h : » and « Article 14 a) : », whose number is « 150 h » and
    « 14 a »;
  - article titles, « Article 2 : Définitions » or « Article 2 - Définitions », with the body on the next line. The
    rest of an article heading is its title only when the heading ends its line, starts with a capital and does not
    end like a sentence, so « Article 4 : Le présent code entre en vigueur. » and « Article 5 : Abrogé » keep their
    rest as text. The anchor quote of a titled article holds its title.
- `lextree toc` and `lextree apply` place a Paragraphe between the Sous-section and the Article, so it holds the
  articles that follow it, as in the Congolese codes. A Paragraphe used to open inside the previous article, and its
  own articles were left beside it. A Paragraphe title is now read like a division title.

## 0.12.0 - 2026-12-02

- `lextree toc` proposes an editable table of contents from recognized French legal headings. `lextree apply`
  checks the reviewed outline against the Working Text and builds a unit tree that preserves every byte of that text.
  A division title cut over several lines, such as « Chapitre VI: » followed by « DE LA RESILIATION DU » and
  « CONTRAT », becomes a one-line title, and its anchor quote spans those lines without changing the text.

- `lextree clean` removes the running headers, footers and page numbers of a paginated text under the new rule D3,
  then joins its pages, so a sentence over two pages is rejoined. A line that edges at least two pages in five is
  furniture, digits aside; headings never are. Callers can name furniture with the optional `furniture` field of an
  input line, written with `#` for any number, which also reaches text without page breaks.

- `lextree clean` joins the lines a PDF cut inside a sentence, under the new rule B6 (rules version 2). A line is
  joined to the next one when it does not end a sentence and is long for its text, ends with a comma or a word such
  as « de » or « la », or starts in lowercase like the next one, and the chain it starts ends a sentence. Narrow
  columns and justified lines spread one word per line are rejoined.
  Headings, page numbers, lines in capitals, lists, enumerations, tables and paragraph openers such as « Vu » or
  « Attendu » are never joined, and short lines laid out on purpose stay apart. When a join puts a list item next to
  a list of another kind or a paragraph, the blank line between them is written in the same run, so a second cleanup
  of a Working Text changes nothing.

## 0.11.0 - 2026-11-29

- `cite` never resolves a citation to the Work that cites it, nor to a record sharing that Work's strict identity key.
  A title is its own Work; a text names its Work with the new optional `work_id` field of the input (output schema 4
  is unchanged). On the corpus, `cite --title` no longer resolves 3,619 titles to themselves, and the benchmark drops
  its `self_resolved` count, which this rule makes zero.
- Read spaced administrative numbers in full (`034 CAB/MIN.FIN/2022`, `MININTER SEDECAC/SLBJ/050/2024`). A run that
  starts with a capital letter and carries a slash continues the number; a run that starts with a digit, a comma or a
  new reference prefix does not, so a date is never absorbed.
- Allow up to two qualifying words between a type and its number (« arrêté exceptionnel n° … »). A function word or a
  second type ends the search, so another act's number is never taken.
- Together these make 95 more corpus titles sufficient and 103 more subjects clear, and resolve 5 more relations.
- Stop naming identity keys « fingerprint » in code and docs, and drop the `fingerprint` column the platform no longer
  has from the `identified_works.csv` snapshot and its export.

- Use Work Kind throughout the French catalogue. Bundle schema 2 uses `kind` in `types.toml` and accepts
  `normative-act` or `case-law` for alias contexts and `lexcite types --context`. The `types` JSONL records carry
  the new bundle revision. Their field layout remains schema 1.
- Use `TypeCatalogue` to read the catalogue, `WorkType` for its rows, `TypePattern` for annotation aliases and
  `TypeMention` for their readings. Rust callers use `IdentityFamily` and `roll_key`. The platform's three
  Lexcite commands continue to emit schema 4.

- Lexcite emits French Work Type keys, output schema 4. `work_type`, the type segment of `key` and `keys`, and the
  `work_type` of each citation now read `loi`, `arrete-ministeriel`, `arret`, `role-constitutionnel`… in place of `law`,
  `ministerial-order`, `court-ruling`, `constitutional-roll`. The French catalogue of `types.toml` is now the one list of
  Work Types (159 types): the platform's types it lacked (rulings per court, rôles, finance laws, framework and community
  acts) joined it, and `data/catalogues/work_types.toml` is gone. Six redundant types merge into their parent:
  `traite-international`, `directive-europeenne`, `reglement-europeen`, `decision-constitutionnelle` and
  `loi-de-financement-de-la-securite-sociale`, and `accord-international` becomes `accord`. `code-de-conduite`,
  `protocole-d-accord` and `reglement-interieur` now name their parent. A consumer must read schema 4 and map stored keys;
  the platform does both in the same release. The corpus snapshot carries the French keys.
- Require Rust 1.99 to build the workspace.
- Add `lexcite types` to report source spans, candidate French type keys and the bundle revision. The catalogue has
  63 root forms and 63 subtypes. Each vocabulary section lives in its own TOML file and Lexcite embeds the assembled
  bundle at build time. The Rust catalogue API lives under `lexcite::lexicon::types`.
- Generate the annotation reader's document type patterns from `aliases.toml`, which also supplies the French taxonomy aliases.
- Give rôles and types of appeal French taxonomy keys in `rolls.toml` and `appeals.toml`. Expose the keys through
  `lexcite::lexicon::roll_key`.
- Make the TOML files the only source of Lexcite's parser vocabulary. Remove the Rust copies of the word lists, month
  names, jurisdiction openings and aliases, title operators, reference prefixes, party markers, and rôle Work Types,
  along with the fallback code that read them. Each rôle and appeal entry now declares its schema 3 `work_type`. The
  `lexicon::OPERATORS`, `lexicon::ROLLS`, and word-list constants are no longer exported.
- Save the Lexcite 0.10.1 benchmark baseline. The corpus now has 287 insufficient titles instead of 155, because an
  agreement dated without signatories or a reference number no longer forms a fingerprint. `parse` runs in 0.057 s
  instead of 0.145 s.
- Lexcite owns its Work Type, Jurisdiction, and Relation Type catalogues in `crates/lexcite/data/catalogues/`, and the
  build generates `lexicon::WORK_TYPES`, `lexicon::JURISDICTIONS`, and `lexicon::RELATION_TYPES` from them. The
  `PLATFORM_*` constants, the generators that read platform exports, and the `work_types.csv` and `jurisdictions.csv`
  snapshots are gone. `dataset/` keeps the corpus snapshot for tests and benchmarks only. Keys and output are unchanged.
- Add 56 types to the French catalogue of `lexcite types`: parliamentary acts (`projet-de-loi`, `amendement`,
  `question-ecrite`), Belgian and Swiss forms (`arrete-royal`, `loi-speciale`, `arrete-federal`), community acts
  (`acte-additionnel`, `reglement-delegue`, `communique-final`), Cour des comptes and court acts (`debet`, `exequatur`,
  `titre-executoire`), procedural acts (`assignation`, `exploit`, `commandement`, `proces-verbal`), and land titles
  (`certificat-d-enregistrement`). Forms that are also common words name an act only before a reference number. `parse`,
  `normalize` and `cite` output is unchanged.
- Add `lexkit::inflect`, a deterministic French inflector: the feminine and plural of adjectives and past
  participles, and the plural and singular of nouns, with their exceptions (`beau` → `belle`, `public` → `publique`,
  `travail` → `travaux`, `sous-section` → `sous-sections`). A word with two accepted forms (`idéal`, `ciel`) or an
  undecidable compound (`décret-loi`) returns an error naming the candidates. Against the LanguageTool French
  dictionary and DELA, it gets 99.0% of common adjectives, 99.9% of common noun plurals, and 98.9% of common noun
  singulars right.
- Let Lexcite word lists name a lemma. The build conjugates `{ verb = …, form = … }` entries with `ablaut` and
  inflects `{ adjective = … }` and `{ noun = … }` entries with `lexkit::inflect`. An entry can state a form to settle
  an ambiguous word or override the rules. The word lists shrink from 197 hand-typed forms to 131 entries and read
  the same words. `ablaut` is a build and test dependency only.
- Describe Lexcite and Lextree in their own terms in code comments instead of naming platform classes and plans.
- Remove the unused `[[vocabulary.citation_phrases]]` table. `cite` reads relation phrases only from its built-in patterns.
- Speed up Lexcite type and title operator matching by reusing folded words and checking only phrases with a matching first word.
- Limit French type lookup at the start of a title to its candidate phrases.
- Reuse folded rôle labels and scan case-number separators directly. Preserve accented suffixes when canonicalizing case numbers.
- Speed up Lextree cleanup by skipping markup checks on plain text and scanning whitespace runs once.

- Lexcite requires a reference number or signatories to form a provisional agreement fingerprint. A date without signatories or a number does not suffice.
- Lexcite keeps both words of `ordonnance-loi` and `décret-loi` when spacing separates a hyphen from either word.

## 0.10.0 - 2026-11-13

### Workspace

- The repository is the lexkit workspace: lexcite moved to `crates/lexcite` with its history, beside a shared `lexkit` crate and the new `lextree`.
  The version, edition and dependency versions live in the root `Cargo.toml`. Run a tool's tasks as `make <tool>.<task>` from the root.
- A release tag `vX.Y.Z` publishes `lexcite-vX.Y.Z-<target>.tar.gz` and `lextree-vX.Y.Z-<target>.tar.gz` with their SHA-256 on one release. lexcite's
  asset names do not change, so the platform's installer reads them as before. CI checks and tests every crate.
- `lexkit` holds `Text` (code points with a folded copy of the same length), folding and tokens, and `lexkit::io` (JSON lines reading and writing,
  the error type of a command).

### lexcite

- No change in behaviour: the parse, normalize and cite output on the 5,306 corpus titles is identical to 0.9.0, and output schema 3 stays.
  `lexcite::text` is a re-export of `lexkit::text`.

### lextree

- `lextree clean` reads JSON lines `{id, text}` and writes each text's Working Text with the cleanup report (`counts` by rule code and up to five
  `samples` per rule), `schema_version` 1 and `rules_version` 1. The rules are the platform's text cleanup (plan 52) moved to Rust: on the 5,327
  stored texts of the dev database the Working Text, counts and samples are identical to the PHP pipeline's, and the command takes 0.33 s for the
  corpus against 1.7 s for the PHP cleanup alone.
- `tests/clean.rs` runs the platform's cleanup test cases and its 35 legacy fixtures; `scripts/parity.sh` repeats the corpus comparison.

## 0.9.0 - 2026-11-12

### Changed

- The identity key is the identity of a text, and the fingerprint is gone (output schema 3). The key writes its numbers in one form (no spaces, lower case, `/` for a
  `-` between two digits, sorted), so `18-034` and `18/034` give one key; before, the key kept them apart and only the fingerprint joined them. A key exists for
  5,151 of the 5,306 corpus titles where a fingerprint existed for 4,290, since a decision is identified by its case number and an agreement by its parties.
- `normalize` gives `keys` (the key and, for a joint act, the key of each number) and `loose_keys` (the same with `*` for the Work Type). `cite` gives each
  citation `keys` (its numbers and day with every Work Type the cited type can designate, in each legal order) and `loose_keys`, and `fingerprint` is removed from
  both. The platform finds a Work with one indexed query on these keys and needs no copy of the Work Type tree. `WorkIndex` resolves by keys, then by loose keys
  when exactly one Work has one: 180 of the 641 cited acts in titles resolve (178 before). A decision has a loose key too (`judicial|*|number|day`, the Jurisdiction left out, since
  a citation rarely names the court), so a decision cited by its number and day is still found when one decision has them. On the 49,070 citations of the stored texts every
  decision and every normative act that 0.8.0 resolved still resolves, except 20 « ordonnance n° …/PMK » citations that 0.8.0 matched to commercial court orders by number
  and day; 51 joint acts and 2 decisions are gained.
- `normalize` also gives `subject`, the clause that describes the act (« portant … »), or null. It is a description and no part of the identity, so a caller keeps it apart from the title.
- `normalize` also gives `missing`, the fields the title lacks to be sufficient (`type`, `number`, `date`, `court`, `parties`), so a form can say what to add; it is empty for a sufficient title.
- `lexcite identify` replaces `fingerprint`: it writes `{id, numbers, key, keys, loose_keys}` for numbers typed by hand and a Work Type.

### Added

- JSON Schemas of the output lines in `schema/output/` (`normalize.v3`, `cite.v3`, `identify.v3`), and a test that checks every line the binary writes against them.
- A CI workflow (`.github/workflows/ci.yml`) that runs `cargo fmt --check`, clippy with warnings as errors and the tests on every push to `main` and every pull request.
- A release workflow (`.github/workflows/release.yml`) that builds static Linux binaries for x86_64 and aarch64 on a `vX.Y.Z` tag and publishes
  them with their SHA-256, and `docs/release.md` with the steps. It has not run yet: the first tag will be its first test.

## 0.7.0 - 2026-11-11

### Changed

- A `-` between two digits counts as `/` in a fingerprint, so `11-002` and `11/002` are one text (`Loi n° 11/002 du 20 janvier 2011`
  was cited in 838 texts as `11/002` and in 413 as `11-002`). A hyphen after a letter stays (`AFFET-IR`). The meaning of `fingerprint` changed, so
  `schema_version` is 2. On the stored texts, distinct cited texts go from 8,657 to 8,369, the texts missing from the corpus from 7,643 to 7,333, and
  the citations resolved to a Work from 4,388 to 5,691 pairs.

## 0.6.0 - 2026-11-11

### Added

- `normalize` and `cite` write `schema_version` (1) in each line, so a reader can refuse a version it does not know
  (`OUTPUT_SCHEMA_VERSION`). It changes when a field is removed, renamed or given another meaning, never for an added
  field. `parse` is unchanged: its records follow the annotation specification. The platform's adapter checks the
  version, and a CLI test covers both commands.

### Changed

- Reference patterns of the 425 case-law Works outside the CCJA, read from the dev database. The constitutional roll is
  `RCONST` however it is written (`R.Const.`, `R const`, `R. cont.`, `Rôle Constitutionnel`), and a revision roll is
  `RREV` (`R.Rév/021` gives `RREV 021`). An order with words before its roll (« Ordonnance en référé-liberté en appel
  RORA 037 », « Ordonnance en référé suspension : ROR 407/422 ») now has that case number, which 20 titles lacked. A
  roll after `N°` (`Arrêt N°R.P 1083`) is written as a roll and keeps its `n°` (`Arrêt n° RP 1083`), because it is the
  number of the decision. 13 more titles are identified, and five titles whose roll was taken for a subject lose it.
- A roll is canonical in its short form, tied to the case number. `Rôle Constitutionnel 1563`, `R.Const. 1563` and
  `R const 1563` all give the case number `RCONST1563` (`RC1606`, `RP292`, `ROR585`…), where they gave three different
  values, so identity keys group them. The canonical title writes the short code too, followed by a space and the number
  (`RC 1606`, `RCONST 1563`), so the number stays a word of its own for search, and never spells a roll out
  (`lexicon::roll_code`, `canonical_case_number`, `display_case_number`). The platform's `WorkTitleRewriter` makes the same choice.
- A roll that opens a title before the parties (« Rôle Pénal 292 - X C/ Y -ARRET du 25/11/2019 ») is the case number, and
  the title reads « Arrêt RP 292 du 25 novembre 2019 - X c/ Y ». 42 corpus titles that had no identity now have one, and
  10 more keys are shared.
- Rolls chained after a slash are one case number in any spelling: « Rôle Pénal 839 / Rôle Pénal 4719 » and
  « RP 839/RP 4719 » both give `RP839/RP4719`, and the canonical title shows `RP 839 / RP 4719`. The reader no longer
  takes « Rôle » for the end of the number, and « 291/333/TSR » is still one number (`display_case_number`).

- The canonical title keeps every word of the title. It rewrites the act's type, numbers and dates where they stand
  and leaves the rest as written, so a decision keeps its description (« Arrêt Rôle Constitutionnel 1606 du 1er mars
  2022 : Requête de … »), a title keeps its own type words (« Note de service », « Code de bonne conduite », « Décret
  d'organisation judiciaire ») and the name of another act (« Avenant n° 009/2024 au contrat n°003/… du 11 août 2018
  … »). On the corpus, titles that lost words go from 318 to 60, all of them a held Jurisdiction moved to the Work's
  metadata.

- lexcite and the platform share one list of Work Types. `dataset/work_types.csv` exports the platform's `work_types`
  table, now with each type's parent, and `scripts/gen_work_types.py` generates `lexicon/work_types.rs`
  (`PLATFORM_WORK_TYPES`, 111 `lexicon::WorkType` with key, French name, `WorkKind` and parent). The hand-written labels
  and parents are gone; the 50 finer types lexcite read are added to the platform by its migration
  `Version20261111124133`. Canonical titles use the platform's names: « Ordonnance juridictionnelle », « Avis
  consultatif », « Décision judiciaire », « Accord international », « Compte rendu du Conseil des ministres ».
- lexcite reads the platform Work Types it did not know: « Code de déontologie », « Code de bonne conduite », « Ordre de
  service », « Formulaire », « Déclaration », « Pacte », « Motion », « Recommandation », « Résolution », and the notices
  « Signification », « Acte de notification », « Publication de l'extrait », « Itératif commandement ». After an
  operator, « déclaration » and « formulaire » name an act only with a number or a date (`COMMON_NOUN_TYPES`).
- A decision that opens with a roll is filed under that roll's Work Type, as on the platform (`lexicon::ROLLS`,
  `roll_work_type`, `title/work_type.rs`): « Arrêt R.Const. 1563 » is a `constitutional-roll`, « Rôle Pénal 2695 - … -ARRET »
  a `criminal-roll`, « Rôle Administratif 319/95 – Acte de Notification » a `procedural-act`. `normalize` gives this Work
  Type; the record's document type is unchanged. A « délibération » is case law, as the platform files it.
- On the 5,306 corpus titles, the Work Type `normalize` gives is the platform's, or a finer one, for 5,231 (4,878 matched
  before). Seven titles are no longer unparseable, and ten more acts are cited.

- lexcite speaks the platform's language for Jurisdictions. `lexicon::Court` and `COURTS` are gone: a Jurisdiction is
  `lexicon::Jurisdiction` (with a `JurisdictionBranch`), and `jurisdiction_names.rs` holds how a Jurisdiction's name
  opens a title and its aliases (`lccja`, « Cour suprême »). The legal order (`CD`, `OHADA`) comes from the
  Jurisdiction Branch. In code, `court_prefix`, `court_from_hint` and `Options::court` are `jurisdiction_prefix`,
  `jurisdiction_from_hint` and `Options::jurisdiction`; the record's `court` and `jurisdiction` fields are
  `Record::jurisdiction` and `Record::legal_order`, and their JSON keeps the specification's names.
- `normalize` returns `jurisdiction` (the platform key), `jurisdiction_name` and `legal_order` in place of
  `jurisdiction_key`, `court` and `jurisdiction`. The command line takes `--jurisdiction-col`, and JSONL input takes
  `jurisdiction` (`court` is still accepted). Records and citations are unchanged byte for byte.
- `docs/design.md` opens with a glossary of the platform terms lexcite uses.
- Names that meant something else in the platform are renamed, with the record's JSON unchanged: `record::Subject`
  is `SubjectClause` (a platform Subject is a topic of a Classification), `record::Source` is `Provenance` (a Work
  Source is a Work's publisher), `index::Resolution` is `CitationResolution` (a Resolution Notice is a Work Request
  email), and "kind" (a platform Work Kind is Normative Act or Case Law) becomes "document type":
  `lexicon::DocumentType`, `NORMATIVE_TYPES`, `JUDICIAL_TYPES`, `ABBREVIATED_TYPES`, `lexicon/types.rs`,
  `reading::document_type` and `TypeContext`, with the record's `DocType` now `DocumentTypeMention`.
- Every operator and relation phrase names one of the platform's 12 Relation Types (`PLATFORM_RELATION_TYPES`, checked
  by tests). The creation operators (« portant création », « instituant ») name `cites` instead of `creates`, which
  the platform does not hold; their specification relation stays `creates`.
- New judicial kind list: court-specific rulings, orders (« de référé », « de mise en état », « d'injonction »,
  « d'homologation »), advisory opinions of the Conseil d'État and the Cour de cassation, and procedural notices
  (acte d'huissier, citation, sommation, commandement, procès-verbal, requête, notification, mise en demeure). In a
  judicial title, this list wins over the judicial kinds of the normative list on the same words. « Requête abréviative
  de délai » and « Requête en vue d'obtenir … » are now procedural acts instead of unparseable.
- New word lists for names and determiners. A name may run through « portant », « instituant », « créant »,
  « régissant » and the prepositions « en », « dans », « avec », « entre », « contre » to its date (« l'Acte
  uniforme portant organisation des sûretés du 15 décembre 2010 »), and through a participle of enactment or delivery
  (« édicté », « promulgué », « délibéré », « pris », « rendu ») to a date after « le » (« l'Ordonnance 07/2012/CCJA
  rendue le 18 avril 2012 »). More adverbs end a name. Possessives, demonstratives and indefinite articles may precede
  a cited act, so « de l'accord … et de son avenant » names two acts. Words that recall an act (« précitée »,
  « susvisée », « dite ») and « ratifiée », « approuvée » were tried and left out: the first lost the date of « la
  loi précitée du 25 juin 2011 », the second dated a convention by its ratification. On the corpus titles and the
  platform statements, 28 citations gain an act or a date and none loses one.
- Kind lookup reads the words at a position once and tries only the kinds that start with them: the corpus parses in
  0.14 s instead of 0.36 s, with the same output.

- Courts resolve to the platform's jurisdictions (`dataset/jurisdictions.csv`, 377 active rows, generated into
  `src/lexicon/jurisdictions.rs` by `scripts/gen_jurisdictions.py`). A court is matched by its full name, ignoring
  punctuation (`Kinshasa/Gombe`, `Kinshasa-Gombe`), or by its abbreviation in capitals (`CSJ`, `C.C.J.A.`).
  `normalize` returns `jurisdiction_key`, and the judicial identity key uses it, so `CCJA : …` and a decision filed
  under the « Cour Commune de Justice et d'Arbitrage » share one key. 2,078 of the corpus's 2,081 courts resolve; the
  other three name no specific court.

### Fixed

- A « Vu » after a visa that ends at `;` or a line break keeps its `based-on` relation when a whole body is read. The gap between the
  two (` ;⏎`) counted as light punctuation, so the new « Vu » was taken for a phrase describing the act before it. On the 5,306 stored texts
  this gives 533 more `based-on` citations (16,140 to 16,673). It also covers a visa that follows one with « telle que modifiée par ».
- « Arrêté ministériel 1er juin 1960 » is dated 1 June 1960 instead of numbered « 1ER ».
- « ORDONNANCE N°0168/PMK/ DU 04 JUIN 2014 » ends its number before « DU ».
- « Arrêt N° RC 1565 du 30 mai 1990 » reads the number « RC 1565 » and its date; 15 CSJ decisions no longer take
  their number and date for a subject.
- A court prefix that runs into registry words ends with the jurisdiction's name: « TRIBUNAL DE GRANDE INSTANCE DE
  KANANGA GREFFE CIVIL Ville de Kananga R.C. 2550 – … » names the « TRIBUNAL DE GRANDE INSTANCE DE KANANGA ».
- A decision named after the parties must be followed by its number, its date or a roll; « du » counts only when a
  date follows. « Rôle Civil 5053/I – Acte de signification du jugement » keeps its roll as the case number.

## 0.5.0 - 2026-11-11

### Added

- `scripts/benchmark.py`: one command that scores extraction and citation detection against gold records, reads the
  corpus (sufficiency, flags, schema validity, shared keys, resolved citations, platform relations recovered) and
  times `parse`. It compares each metric with `benchmarks/baseline.json` and exits with 1 on a regression.
- `tests/data/citations.v1.jsonl`: 42 statements from the platform's expression units with 53 hand-checked citations,
  and `scripts/compare_citations.py` to score them.
- `scripts/sample_gold.py` and `gold/v1/`: the 400-title calibration set of section 7, drawn by stratum with duplicate
  groups, as 360 pre-filled drafts and 40 blind titles.

### Changed

- The crate is organised by duty. `text` holds the code-point text, `lexicon` one word list per file, `record` the
  records of the specification, and `reading` the recognisers of one piece at a position (date, reference, kind,
  identification zone, operator, name, judicial pieces). `title::parse_title` coordinates `Head`, `Tail`, `agreement`
  and `Flags`; `citation::scan` coordinates `finder`, `phrases`, `governance` and `scope`; `identity` holds the
  sufficiency rule, the identity key and the canonical title. The command line is split into commands, input readers
  and stats. Every output is byte for byte the same on the corpus, the platform statements and both gold sets.
- Flags and identity fields are types (`Flag`, `IdentityField`), act ids come from `ActIds`, and `assess` takes an
  `Evidence`. Their JSON is unchanged.
- Lexicon tests check every list: specification values against the schema, Work Types against their labels and the
  platform's 61 types, entries folded and listed once. `docs/lexicon.md` says how to add an entry.
- The README is a short overview in the shape of the drc-legal-ner project: what lexcite does and how it differs
  from the LLM-based approach, how to cite the previous work, and usage in steps. Command details moved to
  `docs/usage.md`, corpus results and known gaps to `docs/benchmark.md`, the file layout to `docs/design.md`.
- New scope word list: books, parts, sub-sections, paragraphs, subdivisions, `art.`, `al.`, dashes, items, sentences,
  tables, headings (« l'intitulé de la loi … »), clauses and stipulations. A hyphenated word (`sous-section`) and the dot
  of `art.` or `al.` stay inside the scope. The adverbs (`partiellement`, `uniquement`, `exclusivement`) narrow an effect
  only inside the relation phrase (« abrogé partiellement par »); « notamment » lists examples and never narrows.
  On the platform's 12,800 statements, 11 relations become partial, 10 of them correctly.
- A Makefile runs the common tasks (`make build`, `test`, `parse`, `normalize`, `cite`, `benchmark`, `sample`, `dataset`).
- The project is renamed from `legal-titles` to `lexcite`: crate, library (`lexcite`), binary (`lexcite`), annotator
  string (`lexcite/<version>`) and folder. The calibration drafts in `gold/v1/` keep the name of the binary that
  pre-filled them.
- New subject introducer list: purpose (« visant », « destiné à »), modification and extinction verbs, grants and
  appointments (« allouant », « promulguant »), injunctions and exemptions (« soumettant », « exonérant »),
  « applicable », « pris » and « pour ». Joined introducers (« modifiant et complétant », « fixant, déterminant ») are
  left out of the subject together. 44 corpus subjects move from ambiguous to clear; no act changes.
- The benchmark counts clear and ambiguous subjects, and ambiguous subjects must not rise.
- « fusionnant » is an operator (spec `other`, platform `replaces`) and an introducer, so « modifiant, complétant et
  fusionnant l'Arrêté … » names the merged act.

### Fixed

- `constitutional-act` reached no Work Type the platform holds; its parent is now `constitution`.
- Dates of international instruments: a name may hold an acronym in brackets, « relatif à », « sur » or « pour », and
  a comma before its date (« Convention … des Nations Unies, du 13 février 1946 »); after « adopté », « signé »,
  « conclu » or « fait », « le » also introduces the date (« signé à Port-Louis le 17 octobre 1993 »). A protocol's
  name runs through the act it is attached to (« Protocole à la Charte africaine … du 11 juillet 2003 »), and a date
  of that act is skipped when a later one dates the protocol (« … de Genève du 12 août 1949 … du 8 juin 1977 »).
- The citation gold set adds 16 statements from an interministerial arrêté of 30 September 2026.
- Citation detection, measured on the citation gold set (relation accuracy 0.80 to 1.00, recall 0.96 to 1.00):
  - plural kinds name one joint act (« les Arrêtés interministériels n° … et n° … »); with no number or date, a plural
    kind is a common noun (« portant approbation des décisions de l'assemblée générale »);
  - a date after the name of an act is read (« la Convention du caissier de l'État du 20 janvier 2004 »);
  - passive phrases (« … sont abrogées », « Sont abrogées l'Ordonnance … », « est modifié comme suit ») act on the act
    named before them in the clause, or after them when the clause opens with them;
  - a phrase after « tel(le)(s) que » with no act named before it no longer speaks for this text, so « Vu tel que
    modifié … le décret … » stays `based-on`;
  - an outgoing scope must be attached to the cited act (« les articles 3 et 4 du Décret », « l'annexe I à l'arrêté »),
    and an incoming one must be a unit of this text before the phrase (« Article 13. - Modifié par »).
- A number that ends with a slash (`005/CAB/MIN-FP/MEL/ du …`) no longer takes the next word. 16 corpus numbers lose a
  trailing « du », with their canonical form and fingerprint.

## 0.4.0 - 2026-11-11

### Changed

- New document kind list: constitutional laws and acts, finance, orientation, enabling and ratification laws,
  presidential and sovereign ordinances, presidential, Prime Minister and executive decrees, prefectural and municipal
  orders, ministerial and presidential decisions, European and community regulations and directives, general
  instructions, ministerial circulars, deliberations, court-specific rulings and orders, additional protocols,
  framework and cooperation agreements, collective conventions and international treaties.
- The longest matching phrase wins for kinds and operators, so list order no longer matters.
- Each new Work Type key has a French label and a parent chain to a type the platform holds, and type compatibility
  follows the whole chain.
- Records carry `spec_version` 1.2.0. The schema's `document_type` list adds `loi_constitutionnelle`,
  `acte_constitutionnel`, `loi_de_finances`, `edit`, `decret_presidentiel`, `arrete_prefectoral` and `arrete_municipal`.

### Fixed

- « Circulaire ministérielle n° … » and « Décision ministérielle n° … » lost their number, because the qualifier was
  read as the start of the subject. 23 corpus titles move from insufficient to sufficient.

## 0.3.0 - 2026-11-11

### Changed

- New operator list: application and execution (« pris pour l'application de », « relatif à l'application de »),
  transposition, recasting (« portant refonte », replaces), lapse (« constatant la caducité »), annulment, renewal and
  extension, substitution, approval and signature, interpretation, creation and organisation, suspension and
  derogation. `modifiant et complétant` stays two joined operators, so EC06 keeps `amends` and `completes`.
- An operator names a related act only when an act follows it. Otherwise it opens the primary subject, which titles
  such as « portant prorogation de l'état de siège » used to lose.
- Records carry `spec_version` 1.1.0. The schema's `relations` list adds `transposes`, `creates` and `suspends`.

## 0.2.0 - 2026-11-11

### Added

- `legal-titles` binary with three commands: `parse` (Annotation Specification v1 records), `normalize` (identity key,
  Identified Work fingerprint, canonical title) and `cite` (citations and relations in free text, with `--index` to
  resolve them to Works). Input as lines, CSV or JSONL; output as JSONL.
- Platform Work Type keys and Relation Types beside the specification's values, taken from the platform's
  `WorkTypeCatalogue` and `RelationInductionCatalogue`.
- Judicial titles as the platform stores them: decisions named after the parties without a dash, spelled-out rolls
  (`Rôle Constitutionnel 1699`, `Recours en Annulation 1101`), procedural notices, parties as claimant and respondent,
  and a court hint for titles whose court moved to the Work metadata.
- Document kinds found in the corpus: Édit, Communiqué, Note, Note d'orientation, Statuts, Lettre, Arrangement, Avis au
  public, Conseil des ministres, `Ordonnance d'organisation judiciaire`, `A.M.` and `A.I.M.`.
- Number lists joined by commas or written without a joiner, a second number after `et` without its prefix, and a date
  written right after a number without `du`.
- NFC in `canonical`, and decomposed accents in titles.
- `dataset/` with the platform's Works, Work Relations and Identified Works, and `scripts/export-dataset.sh` to refresh it.

### Changed

- Records are serialised with serde and validate against `schema/annotation.schema.v1.json` for all 5,306 corpus titles.
- Impossible calendar dates are kept as written and marked `ocr_suspected`.

## 0.1.0

- Standard-library parser for the eight gold records and EC09 to EC20 of the specification.
