//! Settles the spacing left after the other steps: rules B4 and B5.
//!
//! A run of spaces between two words becomes one space. A run of three or more is counted as a wide gap first, because
//! it often lays out columns (a signature, a table of figures) that a later structuring step may want to rebuild. The
//! indentation of a nested list line is not between words and stays. Stacks of blank lines become one blank line, and
//! the text loses its leading and trailing blank lines and spaces.

use super::{group, pattern, replace, Recorder, Rule};

pattern!(WIDE_GAP, r"(?<=\S) {3,}(?=\S)");
pattern!(SPACE_RUN, r"(?<=\S)[ \x{00A0}\x{202F}]{2,}");
// The platform's pattern has no `u` flag, so `\S` and `\d` are byte classes: written out here for ASCII.
pattern!(
    EDGE,
    r"(?m)[ \t]+$|^ +(?=(?!(?:-|[0-9]+\.) )[^\t\n\x0B\x0C\r ])"
);
pattern!(BLANK_STACK, r"\n{3,}");

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    for gap in WIDE_GAP.find_iter(text).flatten() {
        rec.edit(
            Rule::WideGap,
            &format!("{} spaces", gap.as_str().len()),
            "1 space",
        );
    }
    let text = replace(&SPACE_RUN, text, |c| {
        rec.count(Rule::SpaceRuns, 1);
        let run = group(c, 0);
        if run.contains(' ') {
            " ".into()
        } else {
            run.chars().take(1).collect()
        }
    });
    let text = replace(&EDGE, &text, |_| {
        rec.count(Rule::EdgeSpaces, 1);
        String::new()
    });
    let text = replace(&BLANK_STACK, &text, |_| {
        rec.count(Rule::BlankLines, 1);
        "\n\n".into()
    });
    text.trim_matches([' ', '\n']).to_string()
}
