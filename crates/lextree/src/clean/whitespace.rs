//! Settles the spacing left after the other steps: rules B4 and B5.
//!
//! A run of spaces between two words becomes one space. A run of three or more is counted as a wide gap first, because
//! it often lays out columns (a signature, a table of figures) that a later structuring step may want to rebuild. The
//! indentation of a nested list line is not between words and stays. Stacks of blank lines become one blank line, and
//! the text loses its leading and trailing blank lines and spaces.

use super::{pattern, replace, Recorder, Rule};

// These rules were regular expressions with lookarounds on the platform (`(?<=\S) {3,}(?=\S)`,
// `(?<=\S)[ \x{00A0}\x{202F}]{2,}` and `(?m)[ \t]+$|^ +(?=(?!(?:-|\d+\.) )\S)`, the last without the `u` flag).
// A backtracking engine over a whole text is slow, so they are written as scans that give the same matches.
pattern!(BLANK_STACK, r"\n{3,}");

const RUN_SPACES: [char; 3] = [' ', '\u{00A0}', '\u{202F}'];

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    let text = space_runs(text, rec);
    let text = edges(&text, rec);
    let text = replace(&BLANK_STACK, &text, |_| {
        rec.count(Rule::BlankLines, 1);
        "\n\n".into()
    });
    text.trim_matches([' ', '\n']).to_string()
}

/// Collapses each run of two or more spaces, no-break spaces and narrow no-break spaces that follows a character
/// that is not whitespace. A run of at least three ordinary spaces between words also records a wide gap.
fn space_runs(text: &str, rec: &mut Recorder) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut previous: Option<char> = None;
    while let Some(c) = chars.next() {
        if RUN_SPACES.contains(&c) && previous.is_some_and(|p| !p.is_whitespace()) {
            let mut length = 1;
            let mut ordinary_spaces = usize::from(c == ' ');
            let mut last = c;
            while let Some(&n) = chars.peek() {
                if !RUN_SPACES.contains(&n) {
                    break;
                }
                length += 1;
                ordinary_spaces += usize::from(n == ' ');
                last = n;
                chars.next();
            }
            if length >= 3
                && ordinary_spaces == length
                && chars.peek().is_some_and(|n| !n.is_whitespace())
            {
                rec.edit(Rule::WideGap, &format!("{length} spaces"), "1 space");
            }
            if length >= 2 {
                rec.count(Rule::SpaceRuns, 1);
            }
            out.push(if ordinary_spaces > 0 { ' ' } else { c });
            previous = Some(last);
            continue;
        }
        out.push(c);
        previous = Some(c);
    }
    out
}

/// Removes the spaces and tabs that end a line, and the spaces that start a line unless a list marker (`- `,
/// `1. `) or another layout character follows them. A line of spaces and tabs only becomes empty.
fn edges(text: &str, rec: &mut Recorder) -> String {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        if !line.is_empty() && line.chars().all(|c| c == ' ' || c == '\t') {
            rec.count(Rule::EdgeSpaces, 1);
            lines.push("");
            continue;
        }
        let mut line = line;
        let content = line.trim_start_matches(' ');
        if content.len() < line.len() && keeps_no_indent(content) {
            rec.count(Rule::EdgeSpaces, 1);
            line = content;
        }
        let kept = line.trim_end_matches([' ', '\t']);
        if kept.len() < line.len() {
            rec.count(Rule::EdgeSpaces, 1);
            line = kept;
        }
        lines.push(line);
    }
    lines.join("\n")
}

/// Whether the text after a line's leading spaces lets them go: it starts with a character that is no layout
/// whitespace, and with no list marker.
fn keeps_no_indent(content: &str) -> bool {
    let Some(first) = content.chars().next() else {
        return false;
    };
    if matches!(first, '\t' | '\x0B' | '\x0C' | '\r' | ' ') {
        return false;
    }
    if content.starts_with("- ") {
        return false;
    }
    let digits = content.bytes().take_while(u8::is_ascii_digit).count();
    !(digits > 0 && content[digits..].starts_with(". "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_gap_sits_between_two_words() {
        let mut rec = Recorder::default();
        let cleaned = process("a    b   \nc  d e   \u{a0}f", &mut rec);
        let report = rec.build();
        assert_eq!(cleaned, "a b\nc d e f");
        assert_eq!(report.count(Rule::WideGap), 1);
        assert_eq!(report.count(Rule::SpaceRuns), 4);
        assert_eq!(report.samples[0].before, "4 spaces");
    }

    #[test]
    fn indentation_before_a_list_marker_stays() {
        let mut rec = Recorder::default();
        assert_eq!(
            edges("  - un\n  12. deux\n  texte  \n \t ", &mut rec),
            "  - un\n  12. deux\ntexte\n"
        );
    }

    #[test]
    fn a_run_without_a_space_keeps_its_first_character() {
        let mut rec = Recorder::default();
        assert_eq!(
            space_runs("a\u{a0}\u{202f}b c  d", &mut rec),
            "a\u{a0}b c d"
        );
    }
}
