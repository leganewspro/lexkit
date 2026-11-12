//! Puts a bold heading that a conversion glued to the text before it on a line of its own: rule C0.
//!
//! Converted codes hold footnotes stuck to the next heading (`…article. 1er**Article. 83.**`). The bold marker is the
//! only sign of the heading, and the inline step removes the markers, so the cut must happen first. It uses the
//! positions the emphasis scan finds, which never fall inside a marked stretch. A line without a marker is left alone.

use super::emphasis::heading_starts;
use super::{is_match, pattern, php, Recorder, Rule};

pattern!(
    BLOCK_MARK_ONLY,
    r"^\s*(?:#{1,6}|>+|[-+*•–▪■○●◦·]|\d{1,9}\.)\s+$"
);

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    if !text.contains('*') {
        return text.to_string();
    }
    text.split('\n')
        .map(|line| {
            let starts = cuttable(line, heading_starts(line));
            if starts.is_empty() {
                line.to_string()
            } else {
                cut(line, &starts, rec)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Drops the positions whose text before is only a block mark (`### `, `> `, `- `, `1. `): that heading is already
/// on its line.
fn cuttable(line: &str, starts: Vec<usize>) -> Vec<usize> {
    starts
        .into_iter()
        .filter(|&start| !is_match(&BLOCK_MARK_ONLY, php::first_chars(line, start)))
        .collect()
}

fn cut(line: &str, starts: &[usize], rec: &mut Recorder) -> String {
    let characters: Vec<char> = line.chars().collect();
    let mut pieces: Vec<String> = Vec::new();
    let mut from = 0;
    for &until in starts.iter().chain(std::iter::once(&characters.len())) {
        pieces.push(characters[from..until].iter().collect());
        from = until;
    }
    for i in 1..pieces.len() {
        let tail = php::last_chars(&pieces[i - 1], 20);
        let head = php::first_chars(&pieces[i], 20);
        rec.edit(
            Rule::HeadingCut,
            &format!("{tail}{head}"),
            &format!("{tail}⏎{head}"),
        );
    }
    pieces.join("\n")
}
