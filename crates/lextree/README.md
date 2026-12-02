# lextree: deterministic cleanup and structure reading for Congolese legal texts

lextree reads the layout of a legal text without a model. Its first command, `clean`, turns a text of any origin
(converted Markdown, HTML remnants, legacy exports with CRLF and soft hyphens) into a Working Text: paragraphs, `- ` and
`n. ` list lines, and pipe tables, with no emphasis, link, heading, quote, HTML or escape syntax. It reports every edit
under one rule of a closed catalogue (A1 to D2), with exact counts and a few samples per rule.

The rules are the Leganews platform's text cleanup (plan 52), moved to Rust. On the 5,327 stored texts of the platform's
dev database, `lextree clean` writes the same Working Text, the same counts and the same samples as the PHP pipeline,
and takes 0.33 s for the whole corpus with its input and output, where the PHP pipeline takes 1.7 s for the cleanup
alone. The `toc` and `apply` commands use the Working Text to propose and then build a tree of legal units.

## Usage

Requires Rust 1.99 or later. Run the commands from `crates/lextree`, or from the repository root as `make lextree.<task>`.

```bash
cd crates/lextree
make build
make test
```

`lextree clean` reads one JSON object per line, `{"id": …, "text": "…"}`, and writes one per line, in the same order.
An optional `"furniture": ["Journal Officiel – # octobre # – Code de Travail", "Page #"]` names running headers and
footers to remove, with `#` for any number; a paginated text also has its furniture detected:

```bash
printf '%s\n' '{"id":"1","text":"Le  **Président**\r\n\r\n\r\n- un"}' | ../../target/release/lextree clean
```

```json
{"counts":{"B1":3,"B4":1,"B5":1,"C7":1},"id":"1","rules_version":2,"samples":[{"after":"Président","before":"**Président**","rule":"C7"}],"schema_version":1,"text":"Le Président\n\n- un"}
```

- `schema_version` is the version of this output line. It changes when a field is removed, renamed or given another meaning.
- `rules_version` is the version of the rule catalogue. Version 1 was the platform's `TextCleanupPipeline::VERSION`;
  version 2 adds D3, which removes running headers, footers and page numbers, and B6, which joins the lines a PDF cut
  inside a sentence. It changes with any rule.
- `counts` holds the number of edits of each rule that fired, by rule code. `samples` holds at most five edits per rule, each
  cut to 80 columns. Samples hold legal wording: show them to reviewers, never log them.

### Review and apply a table of contents

With `lextree` and `jq` on your PATH, run cleanup once and use its Working Text for both commands. This example
reviews one record.

```bash
printf '%s\n' '{"id":"act","text":"Chapitre I : Dispositions générales\nArticle 1er. Le présent arrêté entre en vigueur ce jour."}' \
  | lextree clean > working.jsonl
lextree toc < working.jsonl > outline.jsonl
jq . outline.jsonl > reviewed.json
```

Open `reviewed.json`. Each entry has a unit kind, a depth, an optional number and title, and a source anchor.
Add or remove entries to correct the boundaries, or edit `depth` to change the hierarchy. The anchor's `line` and
`column` are one-based Unicode code-point positions in the Working Text. Copy the exact heading into `quote`. Most
headings start in column 1. Keep entries in source order and keep their quotes on one line. The number and title are
metadata and can be corrected independently of the quote.

```bash
jq -c --slurpfile review reviewed.json \
  '. + {toc: ($review[0] | del(.id))}' working.jsonl | lextree apply
```

`toc` writes `id`, `schema_version`, `source_digest` and `entries`. For `apply`, put the last three fields inside
`toc` beside the original `id` and `text`. The digest ties the outline to the exact Working Text. If you edit the
Working Text, extract a new outline before applying it.

`apply` writes `id`, `schema_version` and the root `body`. Each unit's `heading.quote` is followed by its ordered
`content` of text and child units. Reading them recursively reproduces the Working Text. An entry of kind `body`
with depth 0 and empty number and title fields (`null`) resumes the root at the anchor, as for a closing signature.
An empty outline returns the entire text in the Body.

## Tasks

```bash
make build       # build the release binary
make test        # unit tests, the platform's cases and fixtures, the command line
make parity      # compare with the platform's PHP pipeline on the dev database (needs the platform checkout and Docker)
make entities    # regenerate the HTML entity table from PHP
```

## Documentation

- [Design](docs/design.md): cleanup rules, platform parity and how the reviewed outline becomes a unit tree
- [Release](../../docs/release.md): how a release of the workspace is cut
