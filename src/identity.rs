//! Identity of the act a title names: which fields single it out (rule U6),
//! and the normalised form two titles of the same work share (rule U2).
//!
//! `assess` decides `identity.basis` and `identity.sufficiency` of a record.
//! `Normalized` is the matcher's input: a family-specific identity key, the
//! fingerprint the platform gives an Identified Work, and a canonical title.
//! Neither decides that two titles are the same work; that stays a matcher
//! decision (section 1).

use serde::Serialize;
use unicode_normalization::UnicodeNormalization;

use crate::date::french;
use crate::lexicon::{work_type_label, Family};
use crate::model::*;
use crate::text::{fold_char, is_combining};

/// Identity basis and sufficiency of a record (section 2, rule U6).
pub fn assess(
    family: Family,
    primary: &Act,
    value: Option<&str>,
    has_related: bool,
    has_court: bool,
    has_parties: bool,
) -> Identity {
    let has_type = primary.document_type.value.is_some();
    let has = |k: ReferenceKind| primary.references.iter().any(|r| r.kind == k);
    let has_number = has(ReferenceKind::Number);
    let has_case = has(ReferenceKind::CaseNumber);
    let has_sequence = has(ReferenceKind::SequenceNumber);
    let has_parent = value == Some("avenant") && has_related;
    let any_date = primary.date.m.status != Status::Absent
        || primary.references.iter().any(|r| r.date.is_some());
    let judicial = family == Family::Judicial;

    let mut basis = Vec::new();
    for (present, field) in [
        (has_type && !judicial, "type"),
        (has_number, "number"),
        (has_case, "case_number"),
        (has_sequence, "sequence_number"),
        (has_parent, "parent_contract"),
        (has_parties, "parties"),
        (any_date, "date"),
        (judicial && has_court, "court"),
    ] {
        if present {
            basis.push(field);
        }
    }
    basis.push("jurisdiction");

    let sufficiency = match family {
        Family::Judicial if has_court && has_number && any_date => Sufficiency::Sufficient,
        Family::Judicial if has_number || has_case => Sufficiency::Partial,
        Family::Judicial => Sufficiency::Insufficient,
        Family::Unnumbered if value == Some("constitution") && any_date => Sufficiency::Sufficient,
        Family::Agreement if has_type && has_parties && any_date => Sufficiency::Sufficient,
        Family::Agreement if has_type || has_number => Sufficiency::Partial,
        _ if has_type && has_number && any_date => Sufficiency::Sufficient,
        _ if has_number && (has_type || any_date) => Sufficiency::Partial,
        _ if has_type && any_date => Sufficiency::Partial,
        _ => Sufficiency::Insufficient,
    };
    Identity { basis, sufficiency }
}

/// A title reduced to what identifies its act.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Normalized {
    pub family: Family,
    /// The specification's `document_type` value.
    pub document_type: Option<&'static str>,
    /// The platform Work Type key.
    pub work_type: Option<&'static str>,
    /// Canonical primary numbers, in title order.
    pub numbers: Vec<String>,
    pub case_numbers: Vec<String>,
    /// The act's day, when the title states one.
    pub date: Option<String>,
    pub court: Option<String>,
    pub jurisdiction: Option<&'static str>,
    pub parties: Vec<String>,
    pub sufficiency: Sufficiency,
    /// Family-specific identity key (section 2); `None` when the title does not suffice.
    pub key: Option<String>,
    /// The platform's Identified Work fingerprint: sorted lower-case numbers and the day.
    pub fingerprint: Option<String>,
    /// The title rewritten in one form: type label, `n°`, French date, then the rest as written.
    pub canonical_title: String,
}

/// Fold a name for comparison: NFC, lower-case, no accents, single spaces.
pub fn fold_name(s: &str) -> String {
    let folded: String = s
        .nfd()
        .filter(|c| !is_combining(*c))
        .map(fold_char)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The fingerprint `IdentifiedWork::fingerprintOf` computes: numbers without
/// spaces, lower-cased, deduplicated and sorted, joined by `+`, then `|` and the day.
pub fn platform_fingerprint<S: AsRef<str>>(numbers: &[S], day: Option<&str>) -> Option<String> {
    let day = day.filter(|d| d.len() == 10)?;
    let mut ns: Vec<String> = numbers
        .iter()
        .map(|n| {
            n.as_ref()
                .chars()
                .filter(|c| !c.is_whitespace())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        })
        .filter(|n| !n.is_empty())
        .collect();
    ns.sort();
    ns.dedup();
    (!ns.is_empty()).then(|| format!("{}|{day}", ns.join("+")))
}

/// Tidy free text for a canonical title: NFC, straight apostrophes, single spaces.
fn tidy(s: &str) -> String {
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

fn head_of(primary: &Act) -> Option<String> {
    let label = primary.document_type.work_type.and_then(work_type_label)?;
    let mut head = label.to_string();
    let mut first = true;
    for r in &primary.references {
        let Some(c) = r.canonical.as_deref() else {
            continue;
        };
        head.push_str(if first { " " } else { " et " });
        match r.kind {
            ReferenceKind::Number | ReferenceKind::SequenceNumber => {
                head.push_str("n° ");
                head.push_str(c);
            }
            ReferenceKind::CaseNumber => head.push_str(&tidy(r.m.raw.as_deref().unwrap_or(c))),
        }
        if let Some(d) = r
            .date
            .as_ref()
            .and_then(|d| d.iso.as_deref())
            .and_then(french)
        {
            head.push_str(" du ");
            head.push_str(&d);
        }
        first = false;
    }
    if let Some(d) = primary.date.iso.as_deref().and_then(french) {
        head.push_str(" du ");
        head.push_str(&d);
    }
    Some(head)
}

/// Reduce a parsed record to its identity.
pub fn normalize(rec: &Record) -> Normalized {
    let primary = rec.primary();
    let refs_of = |k: ReferenceKind| -> Vec<String> {
        primary
            .map(|a| {
                a.references
                    .iter()
                    .filter(|r| r.kind == k)
                    .filter_map(|r| r.canonical.clone())
                    .collect()
            })
            .unwrap_or_default()
    };
    let numbers = refs_of(ReferenceKind::Number);
    let case_numbers = refs_of(ReferenceKind::CaseNumber);
    let date = primary.and_then(|a| a.day().map(str::to_string).or_else(|| a.date.iso.clone()));
    let work_type = primary.and_then(|a| a.document_type.work_type);
    let court = rec
        .court
        .as_ref()
        .and_then(|c| c.raw.as_deref())
        .map(fold_name);
    let parties: Vec<String> = rec
        .parties
        .iter()
        .filter_map(|p| p.m.raw.as_deref())
        .map(fold_name)
        .collect();
    let day = primary.and_then(Act::day);

    let key = match rec.identity.sufficiency {
        Sufficiency::Insufficient => None,
        _ => Some(identity_key(
            rec.family,
            work_type,
            &numbers,
            &case_numbers,
            date.as_deref(),
            court.as_deref(),
            &parties,
            rec.jurisdiction.value,
        )),
    };

    let canonical_title = match primary.and_then(head_of) {
        Some(head) if rec.family == Family::Judicial => {
            let mut s = head;
            if let [a, b, ..] = rec.parties.as_slice() {
                s.push_str(" - ");
                s.push_str(&tidy(a.m.raw.as_deref().unwrap_or("")));
                s.push_str(" c/ ");
                s.push_str(&tidy(b.m.raw.as_deref().unwrap_or("")));
            }
            s
        }
        Some(head) => {
            let chars: Vec<char> = rec.title.chars().collect();
            let rest: String = chars[rec.head_end.min(chars.len())..].iter().collect();
            let rest = tidy(rest.trim_start_matches([',', ';', ' ']));
            if rest.is_empty() {
                head
            } else {
                format!("{head} {rest}")
            }
        }
        None => tidy(&rec.title),
    };

    Normalized {
        family: rec.family,
        document_type: primary.and_then(|a| a.document_type.value),
        work_type,
        fingerprint: platform_fingerprint(&numbers, day),
        numbers,
        case_numbers,
        date,
        court,
        jurisdiction: rec.jurisdiction.value,
        parties,
        sufficiency: rec.identity.sufficiency,
        key,
        canonical_title,
    }
}

#[allow(clippy::too_many_arguments)]
fn identity_key(
    family: Family,
    work_type: Option<&str>,
    numbers: &[String],
    case_numbers: &[String],
    date: Option<&str>,
    court: Option<&str>,
    parties: &[String],
    jurisdiction: Option<&str>,
) -> String {
    let date = date.unwrap_or("-");
    let ty = work_type.unwrap_or("-");
    let juris = jurisdiction.unwrap_or("-");
    match family {
        // Administrative acts: the set of primary numbers, order ignored.
        Family::Administrative => {
            let mut ns = numbers.to_vec();
            ns.sort();
            format!("administrative|{ty}|{}|{date}|{juris}", ns.join("+"))
        }
        Family::Judicial => {
            let number = if numbers.is_empty() {
                case_numbers.join("+")
            } else {
                numbers.join("+")
            };
            format!("judicial|{}|{number}|{date}", court.unwrap_or("-"))
        }
        Family::Agreement if numbers.is_empty() => {
            let mut ps = parties.to_vec();
            ps.sort();
            format!("agreement|{ty}|{}|{date}", ps.join("+"))
        }
        f => {
            let family = serde_json::to_value(f)
                .ok()
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            format!("{family}|{ty}|{}|{date}|{juris}", numbers.join("+"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_matches_the_platform() {
        assert_eq!(
            platform_fingerprint(&["0002/AB/MIN/TVCD/2021"], Some("2021-07-29")).as_deref(),
            Some("0002/ab/min/tvcd/2021|2021-07-29")
        );
        assert_eq!(
            platform_fingerprint(&["924/CAB", "002/CAB"], Some("2013-08-05")).as_deref(),
            Some("002/cab+924/cab|2013-08-05")
        );
        assert_eq!(platform_fingerprint(&["1"], None), None);
        assert_eq!(platform_fingerprint::<&str>(&[], Some("2013-08-05")), None);
    }

    #[test]
    fn names_fold() {
        assert_eq!(fold_name("Conseil d’État"), "conseil d etat");
    }
}
