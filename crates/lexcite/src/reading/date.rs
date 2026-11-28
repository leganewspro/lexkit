//! French date expressions: `16 septembre 2026`, `1er juin 2026`,
//! `14 janv. 2003`, `30/06/2026`, `juin 2026`. Positions are code-point indices.

use crate::lexicon::vocabulary::active;
use crate::record::{DateMention, Mention, Precision, Status};
use crate::text::Text;

/// Digits at `i`: (value, end, count).
fn digits(t: &Text, i: usize) -> Option<(u32, usize, usize)> {
    let mut j = i;
    let mut v: u32 = 0;
    while j < t.len() && t.chars[j].is_ascii_digit() && j - i < 9 {
        v = v * 10 + t.chars[j].to_digit(10)?;
        j += 1;
    }
    (j > i).then_some((v, j, j - i))
}

fn is_boundary(t: &Text, i: usize) -> bool {
    t.at(i).is_none_or(|c| !c.is_alphanumeric())
}

fn year_at(t: &Text, i: usize) -> Option<(u32, usize)> {
    let (y, e, n) = digits(t, i)?;
    (n == 4 && is_boundary(t, e)).then_some((y, e))
}

/// A month name or abbreviation at `i`, with an optional abbreviation dot.
fn month_at(t: &Text, i: usize) -> Option<(u32, usize)> {
    let e = t.word_end(i)?;
    let w = t.folded(i, e);
    let (_, m) = active()
        .calendar
        .aliases
        .iter()
        .find(|(name, _)| *name == w)?;
    let full = active().calendar.month_names[*m as usize - 1]
        .chars()
        .count()
        == e - i;
    let e = if !full && t.at(e) == Some('.') {
        e + 1
    } else {
        e
    };
    Some((*m, e))
}

fn days_in(m: u32, y: u32) -> u32 {
    match m {
        2 if (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn make(t: &Text, s: usize, e: usize, y: u32, m: u32, d: Option<u32>) -> DateMention {
    let Some(d) = d else {
        return DateMention {
            m: Mention::clear(t, s, e),
            iso: Some(format!("{y:04}-{m:02}")),
            precision: Some(Precision::Month),
        };
    };
    if d == 0 || d > days_in(m, y) {
        // `31 juin 2026`: written, but impossible. Kept as written (rule G11).
        return DateMention {
            m: Mention::at(t, s, e, Status::OcrSuspected).with_note("Impossible calendar date."),
            iso: None,
            precision: None,
        };
    }
    DateMention {
        m: Mention::clear(t, s, e),
        iso: Some(format!("{y:04}-{m:02}-{d:02}")),
        precision: Some(Precision::Day),
    }
}

/// Parse a date expression starting exactly at `p`. Returns the mention and its end.
pub fn parse_date(t: &Text, p: usize) -> Option<(DateMention, usize)> {
    if let Some((d, e1, n1)) = digits(t, p) {
        // dd/mm/yyyy, dd-mm-yyyy, dd.mm.yyyy
        if n1 <= 2 && matches!(t.at(e1), Some('/' | '-' | '.')) {
            let sep = t.at(e1);
            if let Some((m, e2, n2)) = digits(t, e1 + 1) {
                if n2 <= 2 && t.at(e2) == sep && (1..=12).contains(&m) {
                    if let Some((y, e3)) = year_at(t, e2 + 1) {
                        return Some((make(t, p, e3, y, m, Some(d)), e3));
                    }
                }
            }
        }
        // 16 septembre 2026 / 1er juin 2026 / 16septembre 2026
        if n1 <= 2 {
            let mut e = e1;
            if t.folded(e1, (e1 + 2).min(t.len())) == "er" && is_boundary(t, e1 + 2) {
                e = e1 + 2;
            }
            let q = t.skip_ws(e);
            let month = month_at(t, q).or_else(|| {
                // `16septembre`: the word starts right after a digit.
                let we = (q..t.len())
                    .take_while(|&j| t.chars[j].is_alphabetic())
                    .last()?
                    + 1;
                let w = t.folded(q, we);
                active()
                    .calendar
                    .aliases
                    .iter()
                    .find(|(n, _)| **n == w)
                    .map(|(_, m)| (*m, we))
            });
            if let Some((m, me)) = month {
                let r = t.skip_ws(me);
                if let Some((y, ye)) = year_at(t, r) {
                    return Some((make(t, p, ye, y, m, Some(d)), ye));
                }
            }
        }
        return None;
    }
    // juin 2026
    let (m, me) = month_at(t, p)?;
    let r = t.skip_ws(me);
    if r == me {
        return None;
    }
    let (y, ye) = year_at(t, r)?;
    Some((make(t, p, ye, y, m, None), ye))
}

/// `du <date>`, `en date du <date>` or `de <date>` at `p` (after whitespace).
pub fn parse_dated_by(t: &Text, p: usize) -> Option<(DateMention, usize)> {
    let p = t.skip_ws_punct(p);
    let after = t
        .match_phrase(p, &["en", "date", "du"])
        .or_else(|| t.word_is(p, "du"))
        .or_else(|| t.word_is(p, "de"))?;
    let q = t.skip_ws(after);
    parse_date(t, q)
}

pub fn ambiguous(mut d: DateMention, note: &str) -> DateMention {
    d.m.status = Status::Ambiguous;
    d.m.note = Some(note.to_string());
    d.iso = None;
    d.precision = None;
    d
}

/// `2026-09-16` as `16 septembre 2026`, `2026-01-01` as `1er janvier 2026`.
pub fn french(iso: &str) -> Option<String> {
    let mut parts = iso.split('-');
    let y = parts.next()?;
    let m: usize = parts.next()?.parse().ok()?;
    let month = active().calendar.month_names.get(m.checked_sub(1)?)?;
    match parts.next() {
        Some(d) => {
            let d: u32 = d.parse().ok()?;
            let day = if d == 1 {
                "1er".to_string()
            } else {
                d.to_string()
            };
            Some(format!("{day} {month} {y}"))
        }
        None => Some(format!("{month} {y}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iso(s: &str) -> Option<String> {
        let t = Text::new(s);
        parse_date(&t, 0).and_then(|(d, _)| d.iso)
    }

    #[test]
    fn written_dates() {
        assert_eq!(iso("16 septembre 2026").as_deref(), Some("2026-09-16"));
        assert_eq!(iso("08 février 2017").as_deref(), Some("2017-02-08"));
        assert_eq!(iso("19 août 2026").as_deref(), Some("2026-08-19"));
        assert_eq!(iso("1er juin 2026").as_deref(), Some("2026-06-01"));
        assert_eq!(iso("16 Septembre 2026").as_deref(), Some("2026-09-16"));
        assert_eq!(iso("14 janv. 2003").as_deref(), Some("2003-01-14"));
        assert_eq!(iso("16septembre 2026").as_deref(), Some("2026-09-16"));
    }

    #[test]
    fn numeric_and_month_dates() {
        assert_eq!(iso("30/06/2026").as_deref(), Some("2026-06-30"));
        assert_eq!(iso("22/01/2020").as_deref(), Some("2020-01-22"));
        assert_eq!(iso("juin 2026").as_deref(), Some("2026-06"));
    }

    #[test]
    fn rejects_non_dates() {
        assert_eq!(iso("32 juin 2026"), None);
        assert_eq!(iso("16/06/26"), None);
        assert_eq!(iso("CAB/MIN"), None);
    }

    #[test]
    fn impossible_dates_are_suspected_not_repaired() {
        let t = Text::new("31 juin 2026");
        let (d, _) = parse_date(&t, 0).unwrap();
        assert_eq!(d.m.status, Status::OcrSuspected);
        assert_eq!(d.iso, None);
    }

    #[test]
    fn span_excludes_du() {
        let t = Text::new("du 30 juin 2026 portant");
        let (d, end) = parse_dated_by(&t, 0).unwrap();
        assert_eq!(d.m.span, Some((3, 15)));
        assert_eq!(end, 15);
    }

    #[test]
    fn french_dates() {
        assert_eq!(french("2026-09-16").as_deref(), Some("16 septembre 2026"));
        assert_eq!(french("2026-01-01").as_deref(), Some("1er janvier 2026"));
    }
}
