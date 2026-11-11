//! The canonical title: the title as written, with the identification of its
//! act in one form.
//!
//! Only the pieces of the primary act are rewritten, where they stand: its
//! document type (`ARRETE MINISTERIEL` → `Arrêté ministériel`), its numbers
//! (`N°0168` → `n° 0168`) and its dates (`du 06/12/2011` → `du 6 décembre 2011`).
//! Every other word is kept, so a canonical title never loses the subject,
//! a description, or the name of another act. A decision whose title opens
//! with its parties is reordered, its identification first (« Arrêt n° 057/2022
//! du 3 mars 2022 - X c/ Y »). A roll is written in its short form, tied to the
//! case number (`RC1606`, not `Rôle Civil 1606`). It is a display form, not an identity.

use crate::lexicon::{display_case_number, is_known_roll, split_case_number, PLATFORM_WORK_TYPES};
use crate::reading::date::french;
use crate::reading::reference::prefix_at;
use crate::record::{Act, Record, ReferenceKind};
use crate::text::{tokens, Text};
use unicode_normalization::UnicodeNormalization;

/// Tidy free text for a canonical title: NFC, straight apostrophes, single spaces.
pub(crate) fn tidy(s: &str) -> String {
    let s: String = s
        .nfc()
        .map(|c| match c {
            '’' | 'ʼ' | '‘' => '\'',
            '\u{00A0}' | '\u{202F}' => ' ',
            c => c,
        })
        .collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Separators that may be left at the edge of a moved part.
const SEPARATORS: &[char] = &[' ', '-', '–', '—', ':', ',', ';', '\u{00A0}'];

pub(crate) fn canonical_title(rec: &Record) -> String {
    let Some(primary) = rec.primary() else {
        return tidy(&rec.title);
    };
    let t = Text::new(&rec.title);
    let (mut edits, leading_roll) = edits_of(&t, primary);
    if edits.is_empty() {
        return tidy(&rec.title);
    }
    edits.sort_by_key(|e| e.0);
    let (start, end) = (edits[0].0, edits.iter().map(|e| e.1).max().unwrap_or(0));
    // A roll that opens the title goes after the decision word: `Arrêt RP292 du …`.
    if let Some((_, _, code)) = &leading_roll {
        let type_end = primary.document_type.m.end().unwrap_or(start);
        edits.push((type_end, type_end, format!(" {code}")));
        edits.sort_by_key(|e| e.0);
    }

    let mut head = String::new();
    let mut at = start;
    for (s, e, with) in &edits {
        if *s < at {
            continue;
        }
        head.push_str(&t.slice(at, *s));
        head.push_str(with);
        at = *e;
    }
    head.push_str(&t.slice(at, end));

    // What precedes the identification, without the pieces that moved or left:
    // a held Jurisdiction opening the title is Work metadata, as on the platform,
    // and a leading roll now stands in the head.
    let mut skipped = Vec::new();
    if let (Some(_), Some((s, e))) = (
        rec.jurisdiction_key,
        rec.jurisdiction.as_ref().and_then(|j| j.span),
    ) {
        if e <= start && t.slice(0, s).trim().is_empty() {
            skipped.push((s, e));
        }
    }
    if let Some((s, e, _)) = &leading_roll {
        skipped.push((*s, *e));
    }
    skipped.sort_unstable();
    let mut before = String::new();
    let mut from = 0;
    for (s, e) in skipped {
        if s >= from && e <= start {
            before.push_str(&t.slice(from, s));
            from = e;
        }
    }
    before.push_str(&t.slice(from, start));
    let after = t.slice(end, t.len());
    let before = before.trim_matches(|c| SEPARATORS.contains(&c) || c == '/');
    if before.is_empty() {
        return tidy(&format!("{head}{}", one_dash(&after)));
    }
    let after = after.trim_matches(SEPARATORS);
    let rest = if after.is_empty() {
        before.to_string()
    } else {
        format!("{before} - {after}")
    };
    tidy(&format!("{head} - {}", rest.replace(" C/ ", " c/ ")))
}

/// `: - Exception…` after the identification: a run of separators with a dash
/// becomes one ` - `; any other run (`, portant…`) stays as written.
fn one_dash(after: &str) -> String {
    let rest = after.trim_start_matches(SEPARATORS);
    let run = &after[..after.len() - rest.len()];
    if run.contains(['-', '–', '—']) && !rest.is_empty() {
        format!(" - {rest}")
    } else {
        after.to_string()
    }
}

/// A rewrite: `[start, end)` of the title and what replaces it.
type Edit = (usize, usize, String);

/// The rewrites of the primary act, and the roll that opens the title before
/// its decision word, which moves instead of being rewritten in place.
fn edits_of(t: &Text, primary: &Act) -> (Vec<Edit>, Option<Edit>) {
    let mut edits = Vec::new();
    let mut leading_roll = None;
    let dt = &primary.document_type;
    let type_start = dt.m.span.map(|(s, _)| s);
    if let (Some((s, e)), Some(raw)) = (dt.m.span, dt.m.raw.as_deref()) {
        edits.push((s, e, type_label(raw)));
    }
    for r in &primary.references {
        let (Some((s, e)), Some(c)) = (r.m.span, r.canonical.as_deref()) else {
            continue;
        };
        if r.kind == ReferenceKind::CaseNumber {
            let shown = display_case_number(&t.slice(s, e)).unwrap_or_else(|| c.to_string());
            if type_start.is_some_and(|ts| e <= ts) {
                leading_roll = Some((s, e, shown));
            } else {
                edits.push((s, e, shown));
            }
        } else if let Some(roll) = judicial_roll_number(&t.slice(s, e)) {
            // `Arrêt N°R.P 1083`: a roll after `n°` is the number of the decision, so it keeps the `n°`.
            edits.push((prefix_start(t, s).unwrap_or(s), e, format!("n° {roll}")));
        } else {
            edits.push((prefix_start(t, s).unwrap_or(s), e, format!("n° {c}")));
        }
        if let Some(d) = &r.date {
            edits.extend(date_edit(t, &d.m.span, d.iso.as_deref()));
        }
    }
    edits.extend(date_edit(
        t,
        &primary.date.m.span,
        primary.date.iso.as_deref(),
    ));
    (edits, leading_roll)
}

/// A number that opens with a roll the platform names, as a title writes it.
fn judicial_roll_number(raw: &str) -> Option<String> {
    let (roll, _) = split_case_number(raw)?;
    is_known_roll(roll)
        .then(|| display_case_number(raw))
        .flatten()
}

/// A date in French words, with the `du` before it in lower case (`DU 04 JUIN 2014`).
fn date_edit(
    t: &Text,
    span: &Option<(usize, usize)>,
    iso: Option<&str>,
) -> Option<(usize, usize, String)> {
    let (s, e) = (*span)?;
    let date = french(iso?)?;
    let du =
        (s.saturating_sub(3)..s).find(|&q| t.word_is(q, "du").is_some_and(|we| t.skip_ws(we) == s));
    Some(match du {
        Some(q) => (q, e, format!("du {date}")),
        None => (s, e, date),
    })
}

/// Where the `n°` written before the number at `p` begins.
fn prefix_start(t: &Text, p: usize) -> Option<usize> {
    (p.saturating_sub(6)..p).find(|&q| prefix_at(t, q).is_some_and(|e| t.skip_ws(e) == p))
}

/// The document type as the title writes it, in sentence case: the name of a
/// Work Type when the words are the same (`ARRET` → `Arrêt`, `Decret` →
/// `Décret`), else the title's own words (`Note de service`, `Code de bonne conduite`).
fn type_label(raw: &str) -> String {
    let words = folded_words(raw);
    if let Some(t) = PLATFORM_WORK_TYPES
        .iter()
        .find(|t| folded_words(t.name) == words)
    {
        return tidy(t.name);
    }
    let raw = tidy(raw);
    let raw = if raw.chars().any(char::is_lowercase) {
        raw
    } else {
        raw.to_lowercase()
    };
    let mut cs = raw.chars();
    cs.next()
        .map(|c| c.to_uppercase().chain(cs).collect())
        .unwrap_or_default()
}

fn folded_words(s: &str) -> Vec<String> {
    let t = Text::new(s);
    tokens(&t, 0, t.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_takes_the_platform_spelling_only_when_the_words_are_the_same() {
        assert_eq!(type_label("ARRETE MINISTERIEL"), "Arrêté ministériel");
        assert_eq!(type_label("Decret"), "Décret");
        assert_eq!(type_label("ORDONNANCE"), "Ordonnance");
        assert_eq!(type_label("Note de service"), "Note de service");
        assert_eq!(
            type_label("CODE DE BONNE CONDUITE"),
            "Code de bonne conduite"
        );
    }
}
