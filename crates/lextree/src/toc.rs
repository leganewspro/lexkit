//! Proposes an editable table of contents for one Working Text.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::heading;
use crate::unit::UnitKind;

/// Version of the editable TOC JSON contract.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Toc {
    pub schema_version: u32,
    pub source_digest: String,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub kind: UnitKind,
    /// Top-level units have depth 1. A Body boundary has depth 0 and resumes the root.
    pub depth: usize,
    pub number: Option<String>,
    pub title: Option<String>,
    pub anchor: Anchor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    /// Line number in the Working Text, starting at 1.
    pub line: usize,
    /// Unicode code-point column, starting at 1.
    pub column: usize,
    /// The exact heading text from the anchor. It may span several lines when a division title continues below
    /// the heading line.
    pub quote: String,
}

crate::clean::pattern!(
    SIGNATURE,
    r"(?i)^(?:ainsi )?fait à .+,\s*le (?:1er|[0-9]{1,2}) \p{L}+ [0-9]{4}\b"
);
crate::clean::pattern!(LIST_LINE, r"^(?:- |[0-9]+\.\s|\|)");

const MAX_TITLE_LINES: usize = 8;

const MAX_TITLE_LINE_CHARS: usize = 160;

pub fn extract(text: &str) -> Toc {
    let mut entries = Vec::new();
    let mut open: Vec<UnitKind> = Vec::new();
    let mut signature = None;
    let mut saw_article = false;
    let mut saw_annex = false;

    let lines = source_lines(text);
    let mut next_line = 0;

    while let Some(&(line_start, raw_line)) = lines.get(next_line) {
        let line_index = next_line;
        next_line += 1;
        let line = raw_line.trim();
        if line.is_empty() || crate::clean::is_match(&LIST_LINE, line) {
            continue;
        }
        let line_number = line_index + 1;
        let first_byte = raw_line.len() - raw_line.trim_start().len();
        let mut column = raw_line[..first_byte].chars().count() + 1;
        if saw_article && !saw_annex && crate::clean::is_match(&SIGNATURE, line) {
            signature.get_or_insert(Anchor {
                line: line_number,
                column,
                quote: line.to_owned(),
            });
            continue;
        }

        let mut starts = heading::inline_starts(line, false);
        starts.push(line.len());
        let mut start = 0;
        for end in starts {
            if let Some(heading) = heading::read(line[start..end].trim_end(), end == line.len()) {
                if heading.kind == UnitKind::Annex {
                    if let Some(anchor) = signature.take() {
                        entries.push(body_boundary(anchor));
                    }
                    saw_annex = true;
                }
                signature = None;
                saw_article |= heading.kind == UnitKind::Article;

                if matches!(heading.kind, UnitKind::Preamble | UnitKind::Annex) {
                    open.clear();
                }
                while open.last().is_some_and(|kind| {
                    *kind == UnitKind::Preamble || kind.rank() >= heading.kind.rank()
                }) {
                    open.pop();
                }
                open.push(heading.kind);
                let mut title = heading.title.map(str::to_owned);
                let mut quote = heading.quote;
                let title_in_capitals = title
                    .as_deref()
                    .is_some_and(|title| !title.chars().any(char::is_lowercase));
                if heading.kind.is_division()
                    && (title.is_none() || title_in_capitals)
                    && end == line.len()
                {
                    if let Some((last, continuation)) =
                        title_lines(&lines, next_line, title_in_capitals)
                    {
                        let (last_start, last_line) = lines[last];
                        let quote_start = line_start + first_byte + start;
                        quote = &text[quote_start..last_start + last_line.trim_end().len()];
                        title = Some(match title {
                            Some(title) => format!("{title} {continuation}"),
                            None => continuation,
                        });
                        next_line = last + 1;
                    }
                }
                entries.push(Entry {
                    kind: heading.kind,
                    depth: open.len(),
                    number: heading.number.map(str::to_owned),
                    title,
                    anchor: Anchor {
                        line: line_number,
                        column,
                        quote: quote.to_owned(),
                    },
                });
            }
            column += line[start..end].chars().count();
            start = end;
        }
    }
    if let Some(anchor) = signature {
        entries.push(body_boundary(anchor));
    }

    Toc {
        schema_version: SCHEMA_VERSION,
        source_digest: source_digest(text),
        entries,
    }
}

/// Reads the title of a division whose heading line has none, such as « Chapitre VI: » followed by
/// « DE LA RESILIATION DU », « CONTRAT ». PDF extraction often cuts such titles into one line per few words and
/// cleanup keeps lines in capitals apart, so the title is read across lines, blank lines included, while the lines
/// are in capitals. A single line in mixed case is also a title when it does not end like a sentence. A title that
/// starts in capitals on the heading line, such as « TITRE I : DES DISPOSITIONS », continues only with lines in
/// capitals. The title is always one line with single spaces. The anchor
/// quote then spans these lines, so the Working Text and its line numbers never change.
fn title_lines(
    lines: &[(usize, &str)],
    from: usize,
    capitals_only: bool,
) -> Option<(usize, String)> {
    let mut parts = Vec::new();
    let mut last = None;

    for (index, (_, raw_line)) in lines.iter().enumerate().skip(from) {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if parts.len() == MAX_TITLE_LINES || !may_be_title(line) {
            break;
        }
        let capitals = !line.chars().any(char::is_lowercase);
        if !capitals && (capitals_only || !parts.is_empty() || line.ends_with(['.', ';', ',', ':']))
        {
            break;
        }
        parts.push(line);
        last = Some(index);
        if !capitals {
            break;
        }
    }

    last.map(|last| {
        (
            last,
            parts
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
        )
    })
}

fn may_be_title(line: &str) -> bool {
    line.chars().count() <= MAX_TITLE_LINE_CHARS
        && line
            .chars()
            .find(|c| c.is_alphabetic())
            .is_some_and(char::is_uppercase)
        && heading::read(line, true).is_none()
        && heading::inline_starts(line, false).is_empty()
        && !crate::clean::is_match(&LIST_LINE, line)
        && !crate::clean::is_match(&SIGNATURE, line)
}

/// Each line of the text with the byte offset where it starts, without its line ending.
pub(crate) fn source_lines(text: &str) -> Vec<(usize, &str)> {
    text.split_inclusive('\n')
        .scan(0, |offset, line| {
            let start = *offset;
            *offset += line.len();
            Some((start, line.lines().next().unwrap_or_default()))
        })
        .collect()
}

fn body_boundary(anchor: Anchor) -> Entry {
    Entry {
        kind: UnitKind::Body,
        depth: 0,
        number: None,
        title: None,
        anchor,
    }
}

pub(crate) fn source_digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}
