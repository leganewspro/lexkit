//! Finds where the bold and italic markers of one line pair up, so the cleanup can cut a glued bold heading before it
//! removes the markers.
//!
//! Converted legal texts hold `**Article. 193.**` for a heading. A marker only counts when it has a partner on the same
//! line, within 600 characters, and sits against text, the way Markdown flanks its delimiters; a lone `*` after a
//! footnote number or in `3 * 4` has no partner. The scan reads the delimiters only, so a line of hundreds of
//! thousands of characters costs one pass. This is the platform's `EmphasisMarkers`.

use super::pattern;
use crate::heading;

/// A marker only pairs with a partner this close, in code points. A marker that finds its partner hundreds of
/// characters later is a stray one, and pairing it would turn every marker after it the wrong way round.
const MAX_SPAN: usize = 600;

pattern!(DELIMITER, r#"\\[\\`*_{}\[\]()#+\-.!|~<>"'&$%,/:;=?@^]|\*+"#);

/// The code-point positions at which a bold heading starts in the line, outside any marked stretch.
pub(super) fn heading_starts(line: &str) -> Vec<usize> {
    if !line.contains('*') {
        return Vec::new();
    }
    let marked = merged(marked_ranges(line));
    heading::starts_in(line, true)
        .into_iter()
        .filter(|&p| !inside(&marked, p))
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Bold,
    Italic,
}

struct Run {
    char_start: usize,
    char_len: usize,
}

struct Token {
    run: usize,
    at: usize,
    kind: Kind,
    closes: bool,
    opens: bool,
}

/// The code-point ranges of the line that markers enclose, markers included, sorted by start.
fn marked_ranges(line: &str) -> Vec<(usize, usize)> {
    if !line.contains('*') && !line.contains('\\') {
        return Vec::new();
    }

    let mut runs = Vec::new();
    let mut tokens = Vec::new();
    let mut byte = 0;
    let mut character = 0;
    for m in DELIMITER.find_iter(line).flatten() {
        character += line[byte..m.start()].chars().count();
        byte = m.end();
        let text = m.as_str();
        if text.starts_with('\\') {
            runs.push(Run {
                char_start: character,
                char_len: 2,
            });
            character += 2;
            continue;
        }

        let length = text.len();
        let kinds: &[Kind] = match length {
            1 => &[Kind::Italic],
            2 => &[Kind::Bold],
            3 => &[Kind::Bold, Kind::Italic],
            _ => &[],
        };
        let before = line[..m.start()]
            .chars()
            .next_back()
            .is_some_and(|c| !is_layout(c));
        let after = line[m.end()..]
            .chars()
            .next()
            .is_some_and(|c| !is_layout(c));
        for (position, &kind) in kinds.iter().enumerate() {
            tokens.push(Token {
                run: runs.len(),
                at: character,
                kind,
                closes: position > 0 || before,
                opens: position + 1 < kinds.len() || after,
            });
        }
        runs.push(Run {
            char_start: character,
            char_len: length,
        });
        character += length;
    }

    let mut open_bold: Vec<usize> = Vec::new();
    let mut open_italic: Vec<usize> = Vec::new();
    let mut partners: Vec<(usize, usize)> = Vec::new();
    for (id, token) in tokens.iter().enumerate() {
        let open = match token.kind {
            Kind::Bold => &mut open_bold,
            Kind::Italic => &mut open_italic,
        };
        if token.closes {
            if let Some(opener) = open.pop() {
                if token.at - tokens[opener].at <= MAX_SPAN {
                    partners.push((opener, id));
                    continue;
                }
                open.clear();
            }
        }
        if token.opens {
            open.push(id);
        }
    }

    let mut ranges: Vec<(usize, usize)> = partners
        .iter()
        .map(|&(opener, closer)| {
            let first = &runs[tokens[opener].run];
            let last = &runs[tokens[closer].run];
            (first.char_start, last.char_start + last.char_len)
        })
        .collect();
    ranges.sort_by_key(|r| r.0);
    ranges
}

/// `LayoutWhitespace::isBlank` for one character: only the ASCII layout characters are blank.
fn is_layout(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0B' | '\x0C')
}

/// The ranges sorted by start, with the ones that overlap joined.
fn merged(ranges: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (start, end) in ranges {
        if let Some(last) = merged.last_mut() {
            if start < last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    merged
}

/// Whether a cut before the code point would fall strictly inside one of the ranges.
fn inside(merged: &[(usize, usize)], position: usize) -> bool {
    merged
        .binary_search_by(|&(start, end)| {
            if position <= start {
                std::cmp::Ordering::Greater
            } else if position >= end {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_bold_markers_around_text() {
        assert_eq!(marked_ranges("a **b** c"), vec![(2, 7)]);
    }

    #[test]
    fn a_lone_asterisk_has_no_partner() {
        assert!(marked_ranges("article 3* et 3 * 4").is_empty());
    }

    #[test]
    fn a_heading_inside_a_bold_stretch_is_not_cut() {
        assert!(heading_starts("**voir l'Article 5. ici**").is_empty());
    }
}
