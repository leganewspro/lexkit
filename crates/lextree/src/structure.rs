//! Builds a unit tree from a reviewed TOC and preserves the source in reading order.

use std::fmt;

use serde::Serialize;

use crate::toc::{self, Anchor, Entry, Toc};
use crate::unit::UnitKind;

/// Version of the structured result JSON.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Unit<'a> {
    pub kind: UnitKind,
    pub number: Option<&'a str>,
    pub title: Option<&'a str>,
    pub heading: Option<&'a Anchor>,
    pub content: Vec<Content<'a>>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Content<'a> {
    Text { text: &'a str },
    Unit { unit: Unit<'a> },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError {
    SchemaVersion(u32),
    SourceChanged,
    InvalidEntry { index: usize, reason: &'static str },
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SchemaVersion(version) => write!(f, "unsupported TOC schema version {version}"),
            Self::SourceChanged => write!(f, "TOC source digest does not match the Working Text"),
            Self::InvalidEntry { index, reason } => write!(f, "TOC entry {index}: {reason}"),
        }
    }
}

impl std::error::Error for ApplyError {}

/// Applies the approved depth and source boundaries. A depth of 1 starts a child of the Body.
/// The source can be reconstructed by reading each heading quote and every content block in order.
pub fn apply<'a>(text: &'a str, toc: &'a Toc) -> Result<Unit<'a>, ApplyError> {
    if toc.schema_version != toc::SCHEMA_VERSION {
        return Err(ApplyError::SchemaVersion(toc.schema_version));
    }
    if toc.source_digest != toc::source_digest(text) {
        return Err(ApplyError::SourceChanged);
    }

    let lines = toc::source_lines(text);
    let mut open = vec![Unit {
        kind: UnitKind::Body,
        number: None,
        title: None,
        heading: None,
        content: Vec::new(),
    }];
    let mut read_until = 0;
    let mut previous_anchor_end = 0;
    let mut previous_position = (0, 1, 0);

    for (index, entry) in toc.entries.iter().enumerate() {
        let invalid = |reason| ApplyError::InvalidEntry {
            index: index + 1,
            reason,
        };
        let (line, column, byte) = previous_position;
        let (line_start, source_line) = entry
            .anchor
            .line
            .checked_sub(1)
            .and_then(|line| lines.get(line))
            .ok_or_else(|| invalid("anchor line is outside the Working Text"))?;
        let (previous_column, previous_byte) = if entry.anchor.line == line {
            (column, byte)
        } else {
            (1, 0)
        };
        let start_in_line = entry
            .anchor
            .column
            .checked_sub(previous_column)
            .and_then(|distance| source_line[previous_byte..].char_indices().nth(distance))
            .map(|(offset, _)| previous_byte + offset)
            .ok_or_else(|| invalid("anchor column is outside the line or out of order"))?;
        let start = line_start + start_in_line;
        if start < previous_anchor_end {
            return Err(invalid(
                "anchors must be in source order and cannot overlap",
            ));
        }
        if entry.anchor.quote.trim().is_empty() || !text[start..].starts_with(&entry.anchor.quote) {
            return Err(invalid("anchor quote does not match the Working Text"));
        }
        previous_position = (entry.anchor.line, entry.anchor.column, start_in_line);
        previous_anchor_end = start + entry.anchor.quote.len();

        validate_depth(entry, &open).map_err(invalid)?;
        add_text(&mut open, &text[read_until..start]);
        if entry.kind == UnitKind::Body {
            close_to(&mut open, 1);
            read_until = start;
        } else {
            close_to(&mut open, entry.depth);
            open.push(Unit {
                kind: entry.kind,
                number: entry.number.as_deref(),
                title: entry.title.as_deref(),
                heading: Some(&entry.anchor),
                content: Vec::new(),
            });
            read_until = previous_anchor_end;
        }
    }
    add_text(&mut open, &text[read_until..]);
    close_to(&mut open, 1);
    Ok(open.pop().expect("root Body"))
}

fn validate_depth(entry: &Entry, open: &[Unit<'_>]) -> Result<(), &'static str> {
    if entry.kind == UnitKind::Body {
        return if entry.depth == 0 && entry.number.is_none() && entry.title.is_none() {
            Ok(())
        } else {
            Err("a Body boundary requires depth 0 and no number or title")
        };
    }
    let parent = entry
        .depth
        .checked_sub(1)
        .and_then(|depth| open.get(depth))
        .ok_or("depth must name an open parent unit")?;
    if parent.kind.rank() >= entry.kind.rank() {
        return Err("unit kind cannot be nested under its parent");
    }
    Ok(())
}

fn add_text<'a>(open: &mut [Unit<'a>], text: &'a str) {
    if !text.is_empty() {
        open.last_mut()
            .expect("open unit")
            .content
            .push(Content::Text { text });
    }
}

fn close_to(open: &mut Vec<Unit<'_>>, keep: usize) {
    while open.len() > keep {
        let unit = open.pop().expect("open child unit");
        open.last_mut()
            .expect("open parent unit")
            .content
            .push(Content::Unit { unit });
    }
}
