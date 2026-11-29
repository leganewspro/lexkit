//! Finding the acts a text names: by a document type with a number or a date, or by a Markdown link to a Work.

use crate::citation::{Citation, CitationRole};
use crate::identity::{citation_keys, citation_loose_keys};
use crate::reading::document_type::{attached_at, match_type, TypeContext};
use crate::reading::name::date_after_name;
use crate::reading::reference::prefix_at;
use crate::reading::zone::{assemble, parse_zone};
use crate::record::{Act, ReferenceKind};
use crate::text::Text;
use regex::Regex;
use std::sync::OnceLock;

fn link_regex() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"\[([^\]]*)\]\(([^)\s]*/(?:works|articles)/([0-9a-fA-F-]{36})[^)]*)\)")
            .expect("link pattern")
    })
}

/// Acts named by a document type, in text order.
fn named_acts(t: &Text) -> Vec<Citation> {
    let mut out: Vec<Citation> = Vec::new();
    let mut i = 0;
    while i < t.len() {
        if t.word_end(i).is_none() {
            i += 1;
            continue;
        }
        let Some(dt) = match_type(t, i, TypeContext::Normative) else {
            i = t.word_end(i).unwrap_or(i + 1);
            continue;
        };
        let type_end = dt.m.end().unwrap_or(i);
        let mut zone = parse_zone(t, type_end);
        if zone.refs.is_empty() && zone.dates.is_empty() {
            if let Some(q) = qualifiers_before_number(t, type_end) {
                let qualified = parse_zone(t, q);
                if !qualified.refs.is_empty() {
                    zone = qualified;
                }
            }
        }
        if zone.dates.is_empty() && !attached_at(t, i) {
            if let Some((d, e)) = date_after_name(t, zone.end.max(type_end)) {
                zone.dates.push((zone.refs.len().checked_sub(1), d));
                zone.end = e;
            }
        }
        let end = t.trim_end(i, zone.end.max(type_end));
        let a = assemble(t, zone, ReferenceKind::Number, None);
        let act = Act {
            act_id: String::new(),
            role: crate::record::Role::Related,
            relations: vec![],
            relation_span: None,
            document_type: dt,
            references: a.references,
            date: a.date,
        };
        let numbers: Vec<String> = act.numbers().into_iter().map(str::to_string).collect();
        let date = act.day().map(str::to_string);
        // A document type alone (« la loi », « le présent arrêté ») names no act.
        let is_constitution = act.document_type.reading.value == Some("constitution");
        if !numbers.is_empty() || date.is_some() || is_constitution {
            out.push(Citation {
                span: (i, end),
                raw: t.slice(i, end),
                role: CitationRole::Cited,
                document_type: act.document_type.reading.value,
                work_type: act.document_type.reading.work_type,
                keys: citation_keys(
                    act.document_type.reading.work_type,
                    &numbers,
                    date.as_deref(),
                ),
                loose_keys: citation_loose_keys(
                    act.document_type.reading.work_type,
                    &numbers,
                    date.as_deref(),
                ),
                numbers,
                date,
                linked_work_id: None,
                relation: None,
                resolved_work_id: None,
            });
        }
        i = end.max(i + 1);
    }
    out
}

/// Words that qualify an act and cannot stand between its type and its number.
const NOT_QUALIFIERS: &[&str] = &[
    "a", "au", "aux", "de", "des", "du", "dont", "en", "et", "l", "la", "le", "les", "ou", "par",
    "pour", "sous", "sur",
];

/// The end of at most two qualifying words after a type (« arrêté exceptionnel », « ordonnance
/// procédurale ») when a number prefix follows them at once. A function word or a second type ends
/// the search, so the number of another act is never given to this one.
fn qualifiers_before_number(t: &Text, type_end: usize) -> Option<usize> {
    let mut p = type_end;
    for _ in 0..2 {
        let w = t.skip_ws(p);
        if w == p && p != type_end {
            return None;
        }
        let e = t.word_end(w)?;
        if NOT_QUALIFIERS.contains(&t.folded(w, e).as_str())
            || match_type(t, w, TypeContext::Normative).is_some()
        {
            return None;
        }
        p = e;
        if t.at(p).is_some_and(|c| !c.is_whitespace()) {
            return None;
        }
        if prefix_at(t, t.skip_ws(p)).is_some() {
            return Some(p);
        }
    }
    None
}

/// Acts named by a Markdown link to a Work.
fn linked_acts(text: &str, t: &Text) -> Vec<Citation> {
    let mut last_byte = 0;
    let mut last_end = 0;
    link_regex()
        .captures_iter(text)
        .map(|c| {
            let m = c.get(0).unwrap();
            let s = last_end + text[last_byte..m.start()].chars().count();
            let e = s + m.as_str().chars().count();
            last_byte = m.end();
            last_end = e;
            let label = Text::new(&c[1]);
            let dt = match_type(&label, 0, TypeContext::Normative);
            Citation {
                span: (s, e),
                raw: t.slice(s, e),
                role: CitationRole::Cited,
                document_type: dt.as_ref().and_then(|d| d.reading.value),
                work_type: dt.as_ref().and_then(|d| d.reading.work_type),
                numbers: vec![],
                date: None,
                linked_work_id: Some(c[3].to_lowercase()),
                keys: Vec::new(),
                loose_keys: Vec::new(),
                relation: None,
                resolved_work_id: None,
            }
        })
        .collect()
}

/// Every act `text` names, in text order: by a link, or by a document type
/// outside any link.
pub(crate) fn find(text: &str, t: &Text) -> Vec<Citation> {
    let links = linked_acts(text, t);
    let mut cites: Vec<Citation> = named_acts(t)
        .into_iter()
        .filter(|c| {
            !links
                .iter()
                .any(|l| l.span.0 <= c.span.0 && c.span.1 <= l.span.1)
        })
        .collect();
    cites.extend(links);
    cites.sort_by_key(|c| c.span.0);
    cites
}
