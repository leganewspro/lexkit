//! The platform Work Type of the Work a title names.
//!
//! It is the Work Type of the primary act's document type, except for a
//! decision filed on a roll. As on the platform (`DocketRoles::leading`), a
//! title that opens with a roll, after the Jurisdiction and the word of the
//! decision, is filed under that roll (« Arrêt R.Const. 291 », « Rôle Pénal
//! 2695 - … -ARRET du … »), unless the court is a tribunal. A roll further on
//! (« CSJ : X C/ Y –Arrêt RC.1344 ») leaves the decision what its word says.
//! A roll followed by a notice of procedure (« Rôle Administratif 319/95 –
//! Acte de Notification ») is a procedural act, except a requête, which opens
//! the case on its roll (« Rôle Constitutionnel 878 - Requête en appréciation »).

use crate::lexicon::{roll_work_type, Family};
use crate::reading::document_type::{match_type, TypeContext};
use crate::reading::reference::case_number_at;
use crate::record::{Act, Mention};
use crate::text::Text;

const PROCEDURAL_ACT: &str = "procedural-act";

pub(crate) fn filed_work_type(
    t: &Text,
    family: Family,
    primary: &Act,
    jurisdiction: Option<&Mention>,
    jurisdiction_key: Option<&str>,
) -> Option<&'static str> {
    let read = primary.document_type.work_type;
    if family != Family::Judicial {
        return read;
    }
    let Some((start, end)) = leading_roll(t, jurisdiction) else {
        return read;
    };
    if procedural_act_after(t, end) {
        return Some(PROCEDURAL_ACT);
    }
    if jurisdiction_key.is_some_and(|j| j.starts_with("tribunal")) {
        return read;
    }
    let raw = t.slice(start, end);
    let roll = raw
        .split(|c: char| c.is_ascii_digit())
        .next()
        .unwrap_or("")
        .trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '.' | '-' | '/'));
    roll_work_type(roll, jurisdiction_key).or(read)
}

/// The case number a title opens with: after the Jurisdiction that opens it,
/// the word of the decision and, for an order, up to three words introduced by
/// `en`, `de` or `sur` (« Ordonnance en référé suspension ROR 376 »).
fn leading_roll(t: &Text, jurisdiction: Option<&Mention>) -> Option<(usize, usize)> {
    let mut p = t.skip_ws(0);
    if let Some((s, e)) = jurisdiction.and_then(|j| j.span) {
        if s == p {
            p = t.skip_ws_punct(e);
        }
    }
    if let Some(e) = match_type(t, p, TypeContext::Judicial).and_then(|d| d.m.end()) {
        p = t.skip_ws(e);
    }
    if let Some(span) = case_number_at(t, p) {
        return Some(span);
    }
    let words = t.words_from(p, 4);
    if !words
        .first()
        .is_some_and(|w| matches!(w.folded.as_str(), "en" | "de" | "sur"))
    {
        return None;
    }
    words[1..]
        .iter()
        .find_map(|w| case_number_at(t, t.skip_ws(w.end)))
}

/// A dash after the case number, then a notice of procedure other than a requête.
fn procedural_act_after(t: &Text, end: usize) -> bool {
    let mut p = t.skip_ws(end);
    if !matches!(t.at(p), Some('-' | '–' | '—' | ':')) {
        return false;
    }
    p = t.skip_ws(p + 1);
    t.word_is(p, "requete").is_none()
        && match_type(t, p, TypeContext::Judicial)
            .is_some_and(|d| d.work_type == Some(PROCEDURAL_ACT))
}
