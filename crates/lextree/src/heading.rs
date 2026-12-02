//! Finds where legal headings start inside one long line, and names the unit kind each one suggests.
//!
//! Some sources, converted from a document, hold hundreds of articles on a single line. A word like « Article » inside
//! a sentence is a cross-reference, not a heading, so a candidate in the middle of a line must be marked as one:
//! wrapped in bold markers, or a capitalized keyword that follows the end of a sentence and is followed by a number
//! and a separator, or a capitalized division with a number and a colon. Cleanup uses this to cut glued bold
//! headings. The TOC reader also checks the syntax of headings in the Working Text.

use crate::unit::UnitKind;

crate::clean::pattern!(
    HEADING,
    concat!(
        r"(?i)(?:(?<![*])(?P<marks>\*{1,3})|(?<!\S))",
        r"(?P<keyword>pr[ée]ambule|livre|partie|titre|chapitre|sous-section|section|article|art|annexe)(?![\p{L}])",
        r"\.?\s*(?P<number>",
        r"\d+(?:\s?(?:er|re|ère|e|ème|bis|ter|quater|quinquies|sexies))?(?![\p{L}\p{N}])",
        r"|(?-i:[IVXLCDM]{1,8}(?:er|re|e)?)(?![\p{L}\p{N}])",
        r"|premier|première|unique|second|seconde",
        r"|(?:deux|trois|quatre|cinq|six|sept|huit|neuf|dix)(?:ième)?(?![\p{L}])",
        r"|un(?![\p{L}])|une(?![\p{L}])",
        r")?"
    )
);
crate::clean::pattern!(SENTENCE_END, r"[.;:!?»)]$");
crate::clean::pattern!(SEPARATOR, r"^[.:\-–—]");
crate::clean::pattern!(
    NUMBER,
    concat!(
        r"(?ix)^(?:",
        r"(?:[0-9]+(?:[.-][0-9]+)*|(?-i:[IVXLCDM]{1,8}))",
        r"(?:[ \t]?(?:ème|ère|er|re|e))?(?:[ \t]?(?:quater|quinquies|sexies|bis|ter))?",
        r"|premi(?:er|ère)|unique|second[e]?|(?:deux|trois|quatr|cinq|six|sept|huit|neuf|dix)(?:ième)?|quatre|un[e]?",
        r")(?![\p{L}\p{N}])"
    )
);
crate::clean::pattern!(POINT_LETTER, r"^[a-zA-Z](?=[.)])");

const LAYOUT: [char; 6] = [' ', '\t', '\n', '\r', '\x0B', '\x0C'];

/// The code-point positions, after the first one, at which a heading starts in the line. With `marked_only`, only
/// headings wrapped in bold markers count, which are the ones to trust in a line that is not too long.
pub fn starts_in(line: &str, marked_only: bool) -> Vec<usize> {
    let mut byte = 0;
    let mut position = 0;
    inline_starts(line, marked_only)
        .into_iter()
        .map(|start| {
            position += line[byte..start].chars().count();
            byte = start;
            position
        })
        .collect()
}

pub(crate) fn inline_starts(line: &str, marked_only: bool) -> Vec<usize> {
    let mut starts = Vec::new();
    for caps in HEADING.captures_iter(line) {
        let Ok(caps) = caps else {
            return starts;
        };
        let m = caps.get(0).expect("group 0");
        if m.start() == 0 || !starts_a_heading(line, &caps, marked_only) {
            continue;
        }
        starts.push(m.start());
    }
    starts
}

pub(crate) struct Heading<'a> {
    pub kind: UnitKind,
    pub number: Option<&'a str>,
    pub title: Option<&'a str>,
    pub quote: &'a str,
}

pub(crate) fn read(text: &str) -> Option<Heading<'_>> {
    let bracketed = text
        .strip_prefix('[')
        .and_then(|text| text.strip_suffix(']'));
    let label = bracketed.unwrap_or(text);
    let keyword_end = label
        .find(|c: char| !c.is_alphabetic() && c != '-' && c != '§')
        .unwrap_or(label.len());
    let keyword = &label[..keyword_end];
    let kind = UnitKind::of_keyword(keyword)?;
    if bracketed.is_some() && kind != UnitKind::Annex {
        return None;
    }

    let after_keyword = &label[keyword_end..];
    let rest = after_keyword.strip_prefix('.').unwrap_or(after_keyword);
    let rest = rest.trim_start();
    let number = NUMBER.find(rest).ok().flatten().or_else(|| {
        (kind == UnitKind::Point)
            .then(|| POINT_LETTER.find(rest).ok().flatten())
            .flatten()
    });
    let unnumbered = matches!(kind, UnitKind::Annex | UnitKind::Preamble);
    if (number.is_none() && !unnumbered) || (number.is_some() && kind == UnitKind::Preamble) {
        return None;
    }
    if number.is_some() && rest.len() == after_keyword.len() && keyword != "§" {
        return None;
    }

    let tail = number.map_or(after_keyword, |m| &rest[m.end()..]);
    let separators: &[_] = if kind == UnitKind::Point {
        &['.', ':', '-', '–', '—', ')']
    } else {
        &['.', ':', '-', '–', '—']
    };
    let trimmed_tail = tail.trim_start();
    let after_separator = trimmed_tail.strip_prefix(separators);
    if trimmed_tail.starts_with("..") {
        return None;
    }
    let title = after_separator.unwrap_or(trimmed_tail).trim_start();
    let title = if trimmed_tail.starts_with('.') {
        title
            .strip_prefix(&['-', '–', '—'][..])
            .unwrap_or(title)
            .trim_start()
    } else {
        title
    };

    let quote = if kind == UnitKind::Article {
        if !trimmed_tail.is_empty() && after_separator.is_none() {
            return None;
        }
        &text[..text.len() - title.len()]
    } else {
        let division_title = kind.is_division() && title.starts_with(char::is_uppercase);
        if !title.is_empty() && after_separator.is_none() && !division_title {
            return None;
        }
        text
    };

    Some(Heading {
        kind,
        number: number.map(|m| m.as_str()),
        title: (kind != UnitKind::Article && !title.is_empty()).then_some(title),
        quote: quote.trim_end(),
    })
}

fn starts_a_heading(line: &str, caps: &fancy_regex::Captures, marked_only: bool) -> bool {
    let marked = caps.name("marks").is_some_and(|m| !m.as_str().is_empty());
    if marked_only && !marked {
        return false;
    }
    let has_number = caps.name("number").is_some_and(|m| !m.as_str().is_empty());
    let keyword = caps.name("keyword").map_or("", |m| m.as_str());
    let kind = UnitKind::of_keyword(keyword);
    if kind == Some(UnitKind::Preamble) {
        return marked;
    }
    if !has_number {
        return false;
    }
    if marked {
        return true;
    }
    let first: String = keyword.chars().take(1).collect();
    if first != first.to_uppercase() {
        return false;
    }
    let m = caps.get(0).expect("group 0");
    let before = line[..m.start()].trim_end_matches(LAYOUT);
    let after = line[m.end()..].trim_start_matches(LAYOUT);
    if crate::clean::is_match(&SENTENCE_END, before) && crate::clean::is_match(&SEPARATOR, after) {
        return true;
    }
    // « Section 3 : Des conditions » glued to a footnote, or a capitalized « Chapitre Ier » right after a bold
    // heading, is a heading: a cross-reference is lowercase.
    kind.is_some_and(UnitKind::is_division) && (after.starts_with(':') || before.ends_with('*'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bold_heading_glued_to_a_footnote_starts_one() {
        let line = "[1] Modifié par la loi. 1er**Article. 83.** Le texte suit.";
        assert_eq!(starts_in(line, true), vec![27]);
    }

    #[test]
    fn a_cross_reference_is_no_heading() {
        assert!(starts_in("conformément à l'article 5 de la loi", false).is_empty());
    }

    #[test]
    fn a_capitalized_article_after_a_sentence_starts_one() {
        assert_eq!(starts_in("fin du texte. Article 2. Suite", false), vec![14]);
    }
}
