//! The identification zone of an act: its numbers and its dates (rules G2, G3, U5).

use super::date::{ambiguous, parse_date, parse_dated_by};
use super::reference::{build, case_number_at, prefix_at, read_reference};
use crate::record::{DateMention, Precision, Reference, ReferenceKind, Scheme, Span};
use crate::text::Text;

/// References and dates read in one identification zone.
#[derive(Debug, Clone)]
pub struct Zone {
    pub refs: Vec<Span>,
    /// Each date with the index of the number it follows (None: before any number).
    pub dates: Vec<(Option<usize>, DateMention)>,
    pub end: usize,
}

/// A date to the day at `p`, written without `du`.
fn day_at(t: &Text, p: usize) -> Option<(DateMention, usize)> {
    if !starts_digit(t, p) {
        return None;
    }
    parse_date(t, p).filter(|(d, _)| d.precision == Some(Precision::Day))
}

fn starts_digit(t: &Text, p: usize) -> bool {
    t.at(p).is_some_and(|c| c.is_ascii_digit())
}

/// Numbers and dates of one act, from `pos` (just after its type words).
pub fn parse_zone(t: &Text, mut pos: usize) -> Zone {
    let mut refs = Vec::new();
    let mut dates = Vec::new();
    // `Arrêté ministériel° 409`: a stray degree sign stands for `n°`.
    if matches!(t.at(pos), Some('°' | 'º')) {
        pos += 1;
    }
    // After `et`, a number may follow without its prefix (`n° 002/CAB et 924/CAB`).
    let mut joined = false;
    loop {
        let after_et = std::mem::take(&mut joined);
        let p = t.skip_ws(pos);
        if let Some(after) = prefix_at(t, p) {
            // `N° RC 1565`: a roll after the prefix is part of the number.
            let q = t.skip_ws(after);
            if let Some(span) = case_number_at(t, q).or_else(|| read_reference(t, q)) {
                refs.push(span);
                pos = span.1;
            } else {
                pos = after;
            }
        } else if let Some((d, e)) = refs.is_empty().then(|| day_at(t, p)).flatten() {
            // `Arrêté ministériel 1er juin 1960`: a bare day is the date, not a number.
            dates.push((None, d));
            pos = e;
        } else if (refs.is_empty() && starts_digit(t, p))
            || (after_et && t.at(p).is_some_and(|c| c.is_ascii_alphanumeric()))
        {
            if let Some(span) = read_reference(t, p) {
                refs.push(span);
                pos = span.1;
            }
        }
        if let Some((d, e)) = parse_dated_by(t, pos) {
            dates.push((refs.len().checked_sub(1), d));
            pos = e;
        } else if !refs.is_empty() && refs.last().is_some_and(|r| r.1 == pos) {
            // `n° 068/2003 3 avril 2003`: a date right after the number, without `du`.
            let q = t.skip_ws(pos);
            if let Some((d, e)) = (q > pos)
                .then(|| crate::reading::date::parse_date(t, q))
                .flatten()
            {
                if d.precision == Some(crate::record::Precision::Day) {
                    dates.push((refs.len().checked_sub(1), d));
                    pos = e;
                }
            }
        }
        // `n° A, n° B` and `N° A N° B` list more numbers of the same act.
        let q = t.skip_ws_punct(pos);
        if !refs.is_empty()
            && q > pos
            && prefix_at(t, q).is_some()
            && !t.chars[pos..q].contains(&'-')
        {
            pos = q;
            continue;
        }
        // `et n° …` continues the same act (G2). So does `et 924/CAB/…`, a
        // second office number written without its prefix.
        if let Some(e) = t.word_is(t.skip_ws_punct(pos), "et") {
            let q = t.skip_ws(e);
            if prefix_at(t, q).is_some() {
                pos = e;
                continue;
            }
            let numbered = |c: char| c.is_ascii_digit() || c.is_ascii_uppercase();
            if !refs.is_empty() && t.at(q).is_some_and(numbered) {
                if let Some(span) = read_reference(t, q) {
                    let raw = t.slice(span.0, span.1);
                    if raw.contains('/') && raw.chars().any(|c| c.is_ascii_digit()) {
                        pos = e;
                        joined = true;
                        continue;
                    }
                }
            }
        }
        break;
    }
    Zone {
        refs,
        dates,
        end: pos,
    }
}

/// What a zone gives an act.
pub struct Assembled {
    pub references: Vec<Reference>,
    pub date: DateMention,
    pub multi_date: bool,
}

/// Turn a zone into references plus the act-level date (rule G3).
pub fn assemble(t: &Text, zone: Zone, kind: ReferenceKind, scheme: Option<Scheme>) -> Assembled {
    let mut refs: Vec<Reference> = zone
        .refs
        .iter()
        .map(|&s| build(t, s, kind, scheme))
        .collect();
    let n = refs.len();
    let mut multi_date = false;
    let date = match zone.dates.len() {
        0 => DateMention::absent("The title gives no date for this act."),
        1 => {
            let (idx, d) = zone.dates.into_iter().next().unwrap();
            if idx.is_none() || idx == Some(n - 1) {
                d
            } else {
                ambiguous(
                    d,
                    "The only date follows a number that is not the last one.",
                )
            }
        }
        _ => {
            for (idx, d) in zone.dates {
                if let Some(i) = idx {
                    refs[i].date = Some(d);
                }
            }
            multi_date = true;
            DateMention::absent(
                "Each number carries its own date. No single date applies to the whole act.",
            )
        }
    };
    Assembled {
        references: refs,
        date,
        multi_date,
    }
}
