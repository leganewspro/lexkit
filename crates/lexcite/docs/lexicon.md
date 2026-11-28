# Extending the lexicon

Edit the relevant file in [`data/lexicon/`](../data/lexicon/) to change the French catalogue or configure vocabulary.
Each table or array of tables has its own file. Lexcite joins these files at build time and embeds the result.
These files are the only copy of the vocabulary. Every vocabulary section is required, and Rust keeps no fallback list.
The French catalogue in `types.toml` is also the list of Work Types. Jurisdictions and Relation Types live in
[`data/catalogues/`](../data/catalogues/).

## French document types

`lexcite types` reads the [French document catalogue](../data/lexicon/types.toml). It defines 159 types: 77 at level 1, 81 at level 2, 1 at level 3.
They cover constitutional, legislative and parliamentary acts, regulatory acts (including Belgian and Swiss forms such as
`arrete-royal` and `loi-federale`), international and community acts (`acte-uniforme`, `acte-additionnel`, `reglement-delegue`),
land titles, court decisions, and procedural acts (`assignation`, `exploit`, `commandement`, `mandat-d-arret`). Civil status
certificates and private or notarial acts are left out: the corpus does not publish them. Every type declares a Work Kind, `normative-act` or `case-law`.
Each level 2 type names its parent. The catalogue includes `decret-en-conseil-d-etat` for review. Its title currently reads as `decret`.
« Loi de finances » and « Loi de finances rectificative » read as `loi`, with « Loi » as the type span.

```sh
printf '%s\n' 'Loi de finances rectificative n°21/028' | lexcite types
printf '%s\n' 'Vu l’Ordonnance - loi n°011/2012' | lexcite types --mentions
printf '%s\n' 'Ordonnance n° 1' | lexcite types --context case-law
lexcite types -i crates/lexcite/dataset/works.csv
```

Each output line carries the parser version and the SHA-256 of the assembled bundle. Mentions carry their original text
and half-open code-point offsets. Multiple candidate keys mean the input leaves the type ambiguous. `--mentions` reads
type phrases throughout the text.

Aliases default to the Work Type's kind. An alias group can declare a Work Kind in `context`. Set `requires_reference = true` to accept an
alias only when the reference reader finds a prefixed number immediately after it. Use it for a form that is also a common word
(« Rapport », « Décharge », « Interpellation »), and list its specific phrases (« Rapport annuel ») without the condition. The matcher applies the condition and chooses
the longest complete form.

[`aliases.toml`](../data/lexicon/aliases.toml) holds the phrases for both `lexcite types` and the annotation reader used by
`parse`, `normalize`, and `cite`. Add a `type_key` for French taxonomy recognition. Add `annotations` to specify the annotation
`value`, catalogued `work_type`, and `family` for the same forms. Each annotation applies to every form in its entry. Entries
with only `annotations` preserve readings such as `loi-de-finances-rectificative`, while `types` reads the generic « Loi » alias.

The build generates `TypePattern` tables from these entries. The annotation reader handles matching and precedence in Rust.
An annotation can declare `mode` for judicial phrases, abbreviations, and the bare « Arrêté » fallback. For a two-word normative
form with a spaced hyphen variant, set `allows_spaced_hyphen = true`.

## Parser vocabulary

The vocabulary tables control title boundaries, title operators, scope terms, month names and aliases, jurisdiction openings
and aliases, reference prefixes, and party markers. Lexcite validates them when it first loads the bundle, and
`cargo test` fails on a duplicate word, an unknown catalogue key, or a title operator `spec` the annotation schema rejects.

A word list in `words.toml` can name a lemma instead of its forms. The build expands it before embedding the bundle:

| Entry | Forms |
| --- | --- |
| `{ verb = "porter", form = "present_participle" }` | `portant` |
| `{ verb = "adopter", form = "past_participle" }` | `adopté`, `adoptée`, `adoptés`, `adoptées` |
| `{ adjective = "relatif" }` | `relatif`, `relative`, `relatifs`, `relatives` |
| `{ noun = "article" }` | `article`, `articles` |

The build conjugates verbs with [`ablaut`](https://crates.io/crates/ablaut), a build-time dependency only, and fails
on a verb it does not know. Adjectives, past participles, and nouns go through `lexkit::inflect`, which knows the
ending rules and their exceptions (`public` → `publique`, `général` → `généraux`, `travail` → `travaux`). A word with
two accepted forms (`idéal`, `ciel`) or an undecidable compound (`décret-loi`) fails the build until the entry states
the form: `{ adjective = "idéal", plural = "idéaux" }`, `{ noun = "décret-loi", plural = "décrets-lois" }`. A stated
form also overrides the rules. Write lemmas with their accents.

To add a new table file, list it in `DEFAULT_LEXICON` in `src/lexicon/vocabulary.rs`. The relation phrases of `cite`
are regular expressions in `src/citation/phrases.rs`. They describe verb endings and voice, so they stay in Rust.

## Rolls

[`rolls.toml`](../data/lexicon/rolls.toml) gives each rôle a French label and a stable key. `RCONST` and « Rôle constitutionnel »
both resolve to `role-constitutionnel`. The first code in `codes` is used when the input spells out the label.
Each entry's `work_type` is the case-law Work Type that the annotation and `normalize` outputs emit.

[`appeals.toml`](../data/lexicon/appeals.toml) records « Recours en annulation ». `RA` reads as `recours-en-annulation` at
the Conseil d'État and as `role-administratif` by default. Use `lexcite::lexicon::roll_key` for the French key.

## Catalogues

Lexcite owns three catalogues. Work Types are the French catalogue of [`types.toml`](../data/lexicon/types.toml): each
row gives the key, French label, definition, Work Kind and optional parent. The TOML field for Work Kind is `kind`.
Jurisdictions and Relation Types are in [`data/catalogues/`](../data/catalogues/). The build generates `WORK_TYPES`,
`JURISDICTIONS`, and `RELATION_TYPES` from them, and rejects duplicate keys, unknown parents, invalid Work Kinds and invalid Jurisdiction Branches. A Jurisdiction's folded name words and its abbreviation come from `name` and `short_name`;
an abbreviation two Jurisdictions share is dropped.

Their keys are what `normalize`, `cite`, and `identify` emit. An application that stores these outputs keeps its own
tables in step with the catalogues. Lexcite reads nothing from it. Use the `annotations` in `aliases.toml` to map
document types to the annotation and `normalize` outputs.
When adding an annotation document type or relation, update the annotation schema and its specification version.

Run `cargo test --workspace` to validate the catalogue and parser. Run `make lexcite.benchmark` to check what changed on the corpus.
