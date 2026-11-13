//! Counts what a text still holds of the noise the cleanup removes, with detectors that share no code with the rules.
//!
//! The cleanup judges itself by its own report, which proves nothing about what it missed. This check reads a text
//! again with independent patterns for each artifact and returns one count per artifact. Run on a source it is the
//! "before" figure; run on a Working Text it must read zero, which is the acceptance test of the cleanup. This is the
//! platform's `CleanupResidue`; its patterns without the `u` flag read `\s`, `\d` and `\b` as ASCII classes.

use super::{pattern, replace};

pattern!(TRAILING_SPACES, r"(?m)[ \t]+$");
pattern!(WHITESPACE_ONLY_LINES, r"(?m)^[ \t]+$");
pattern!(SPACE_RUNS, r"(?<=\S) {2,}(?=\S)");
pattern!(BLANK_STACKS, r"\n{3,}");
pattern!(TABS, r"\t");
pattern!(RULES, r"(?m)^(?:-{3,}|\*{3,}|_{3,})[ \t]*$");
pattern!(
    EMPHASIS_PAIRS,
    r"\*\*(?=[^\s*])[^*\n]*(?<=[^\s*])\*\*|__(?=[^\s_])[^_\n]*(?<=[^\s_])__"
);
pattern!(
    ENTITIES,
    r"(?i)&(?:amp|lt|gt|quot|apos|nbsp|#[0-9]+|#x[0-9a-f]+);"
);
pattern!(INVISIBLE, r"[\x{00AD}\x{200B}-\x{200D}\x{2060}\x{FEFF}]");
pattern!(CONTROL, r"[\x00-\x08\x0B\x0C\x0E-\x1F\x7F\x{80}-\x{9F}]");
pattern!(
    LINKS,
    r"(?i)\[[^\]\n]*\]\((?:[a-z][a-z0-9+.\-]*:|/|#)[^)\n]*\)"
);
pattern!(IMAGES, r"!\[[^\]\n]*\]\(");
pattern!(ESCAPES, r"\\[`*_{}\[\]()#+\-.!~<>]");
pattern!(
    MARKED_LINE_START,
    r"(?m)^[ \t]*(?:\\[*+])+(?=[\t\n\x0B\x0C\r ])"
);
pattern!(
    HTML_TAGS,
    r"(?i)</?(?:p|div|span|b|i|u|em|strong|sup|sub|font|table|tr|td)(?![A-Za-z0-9_])[^<>]*>"
);
pattern!(HEADING_MARKS, r"(?m)^#{1,6}[\t\n\x0B\x0C\r ]");
pattern!(QUOTE_MARKS, r"(?m)^>");
pattern!(FOREIGN_BULLETS, r"(?m)^[ \t]*[*+•–▪■○●◦·][ \t]");
pattern!(
    INDENTED_PARAGRAPHS,
    r"(?m)^ +(?!(?:-|[0-9]+\.) )[^\t\n\x0B\x0C\r ]"
);
pattern!(
    PAGE_CHROME,
    r"(?im)^(?:haut de la page|[-–—]\s*\d{1,4}\s*[-–—])$"
);

/// The number of occurrences of each artifact, in a fixed order, zero for an artifact that is absent.
pub fn residue(text: &str) -> Vec<(&'static str, usize)> {
    let unmarked = replace(&MARKED_LINE_START, text, |_| String::new());
    let count = |regex: &fancy_regex::Regex, t: &str| regex.find_iter(t).flatten().count();
    vec![
        ("trailing_spaces", count(&TRAILING_SPACES, text)),
        ("whitespace_only_lines", count(&WHITESPACE_ONLY_LINES, text)),
        ("space_runs", count(&SPACE_RUNS, text)),
        ("blank_stacks", count(&BLANK_STACKS, text)),
        ("tabs", count(&TABS, text)),
        ("rules", count(&RULES, text)),
        ("emphasis_pairs", count(&EMPHASIS_PAIRS, text)),
        ("entities", count(&ENTITIES, text)),
        ("invisible_characters", count(&INVISIBLE, text)),
        ("control_characters", count(&CONTROL, text)),
        ("links", count(&LINKS, text)),
        ("images", count(&IMAGES, text)),
        ("escapes", count(&ESCAPES, &unmarked)),
        ("html_tags", count(&HTML_TAGS, text)),
        ("heading_marks", count(&HEADING_MARKS, text)),
        ("quote_marks", count(&QUOTE_MARKS, text)),
        ("foreign_bullets", count(&FOREIGN_BULLETS, text)),
        ("indented_paragraphs", count(&INDENTED_PARAGRAPHS, text)),
        ("page_chrome", count(&PAGE_CHROME, text)),
    ]
}
