# Design

lextree turns a legal text into data the Leganews platform can structure. Its first job is the cleanup that comes before
any structuring: a Working Text with one closed grammar, whatever the source looked like. The structure reading that
follows (headings, divisions, articles) reads that grammar only.

## Cleanup

`clean::clean` runs nine steps in a fixed order. Each is a pure function of the text and the run's `Recorder`.

| Step | Module | Rules | What it does |
| --- | --- | --- | --- |
| Page furniture | `pages` | D3 | Running headers, footers and page numbers of a paginated text removed, pages joined |
| Characters | `character` | A1 to A6, B1 | Control and zero-width characters, line breaks, entities, soft hyphens, NFC, unusual spaces |
| HTML | `html` | C8 | A closed list of tags: block tags and `<br>` end the line, inline tags go |
| Glued headings | `heading_cut` | C0 | A bold heading stuck to the text before it gets its own line, before the markers go |
| Hyphen runs | `rule_run` | C4a | Five hyphens or more inside a line end it |
| Inline markup | `inline` | C1, C7, C9, C10 | Escapes, emphasis, code, links (label kept) and images |
| Blocks | `block`, `list_runs` | B2, B3, C2 to C6, D1, D2 | Quote and heading marks, rules, page chrome, canonical lists and tables |
| Whitespace | `whitespace` | B3, B4, B4a, B5 | Space runs, edge spaces, blank-line stacks |
| Wrapped lines | `reflow` | B6 | A sentence a PDF cut at the page width becomes one line again |

The order matters: entities are decoded before the Markdown is read, a bold heading is cut before its markers go, the
inline markers go before the blocks are read so a bold-wrapped list item is the list item it is, and the spacing is
settled last. `residue` reads a text again with detectors that share no code with the rules; on a Working Text every
count must be zero.

## Parity with the platform

The rules were written and measured in PHP on the platform, which has stored Working Texts made by them. lextree keeps
their behaviour character for character, and the same `RULES_VERSION`, so a stored Working Text is the one lextree writes
for the same source.

- Most rules are the platform's regular expressions, compiled with `fancy-regex` because they use lookarounds. A pattern
  that ran without PHP's `u` flag reads `\s`, `\d` and `\b` as ASCII classes, and is written out that way here.
- The whitespace rules (B3, B4, B4a) are scans instead of patterns: their lookarounds on fancy-regex's backtracking engine
  cost seven seconds on the corpus. Each scan gives the matches the pattern gave, and the parity check proves it.
- The PHP functions whose behaviour a rule depends on (`trim` without a character list, `mb_strimwidth`, `(int)`) are in
  `clean::php`. The entity table is generated from PHP's own `html_entity_decode` (`scripts/gen_entities.php`).
- `tests/clean.rs` runs the platform's `TextCleanupPipelineTest` cases (exported to `tests/data/clean_cases.v1.jsonl`) and
  its 35 legacy fixtures with the Working Text and counts PHP wrote for each. `scripts/parity.sh` compares the command
  with the PHP pipeline on every stored text of the dev database: 5,327 texts, no difference in text, counts or samples.

A change to a rule from now on is made here, raises `RULES_VERSION`, and updates the expected files with the reason.

### Rules version 2: page furniture (D3) and wrapped lines (B6)

A PDF repeats its furniture on every page (a journal's running title, the page number), and `pdftotext` marks each
page with a form feed. D3 runs first, while the form feeds are there. It reads the first and last three lines of each
page, reduced to a shape (lowercase, single spaces, each run of digits as `#`), and a shape that edges at least two
pages in five, and at least three pages, is furniture. Only those edge lines are removed, a heading is never
furniture, and the pages are then joined without the blank lines around the break, so B6 can rejoin a sentence that
runs over two pages. A caller can also name furniture with `clean_with` and `Options::furniture`, or the `furniture`
field of a `lextree clean` input line, written with `#` for any number. A named line is removed wherever it stands
as a whole line, with or without form feeds. B6 also drops a lone page number that sits inside an open sentence,
counted under D3, for text pasted without its page breaks. On the Code du travail, D3 removes the running title and
the page number of 77 pages.

Text extracted from a PDF keeps the page width, so a sentence arrives as several lines. B6 joins a line that does not
end a sentence or a hyphen to the next one when the line is long for its text, ends with a comma or a word a sentence
cannot end on (« à », « de », « la », « leur »), or starts in lowercase like the next one. The last cue rejoins a
justified line a converter spread one word per line. The next line must be neither a heading, a page number, a line in
capitals, a list or enumeration line, a table line, nor a paragraph opener (« Vu », « Considérant », « Attendu »,
« Fait à »). A chain of joins is kept only when it ends a sentence. The width is three quarters of the length nine
prose lines in ten stay under, between 30 and 50 characters, so short lines laid out on purpose (a court's
composition, signatories) stay apart. It runs last, on settled spacing.

`pdftotext` reads each page in reading order, so a page that opens with one wide column and goes on with two narrow
ones comes out as the wide block, then the left column, then the right one. A column or page break leaves a blank line,
even inside a sentence, so B6 also joins across one blank line when it interrupts wrapped lines (two or more in the
chain) or a line ending on a binding word, the line before it does not end with a comma, and the line after it starts
in lowercase. A one-line paragraph before a gap (« Au fond, ») stays a paragraph. The width stays measured over the
whole text: measured per block, a court's composition of short lines would read as wrapped. On the Code du travail
extracted from a two-column PDF, D3 and B6 take 7,146 lines down to 2,279.

A justified line that a converter spread one word per line leaves fragments of one or two words, some capitalized
(« Sociales », « Prévoyance »). A fragment goes on to the next line when that line starts in lowercase, or when the
fragment itself was joined to the line before it: a sentence does not end on a bare word. A chain that comes right
before a list or enumeration line (« a) », « 1° », « - », indented or not) also counts as ended, since it introduces
the list even when the extraction lost its colon.

The platform's PHP pipeline has no B6, so its stored Working Texts are rules version 1. In the legacy fixtures, B6
joins 53 lines in three CCJA decisions, all inside a sentence, and `data/clean_fixtures.v1.jsonl` holds those texts
and counts. The platform test cases are unchanged. `scripts/parity.sh` compares with the PHP pipeline and now differs
by B6 exactly.

## Next

Structure reading: find the headings of a Working Text (`heading` already finds where they start in a line, with the
platform's rules), number them (`IV`, `premier`, `12 bis`, `unique`), and nest them into a tree of units
(`unit::UnitKind`) with code-point offsets into the Working Text, the same offset unit lexcite uses.
