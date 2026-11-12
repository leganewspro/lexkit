//! Identity of the act a title names: which fields single it out (rule U6),
//! and the normalised form two titles of the same work share (rule U2).
//!
//! `sufficiency::assess` decides `identity.basis` and `identity.sufficiency` of
//! a record. `Normalized` is the matcher's input: a family-specific identity
//! key, every key that designates the text, and a canonical title. Neither decides that two titles are the same work; that stays a
//! matcher decision (section 1).

use crate::identity::canonical::canonical_title;
use crate::identity::key::{
    identity_key, identity_keys, title_loose_keys, typed_keys, typed_loose_keys,
};
use crate::lexicon::Family;
use crate::record::{AppliesTo, Record, ReferenceKind, Sufficiency};
use crate::text::Text;
use serde::Serialize;

mod canonical;
mod key;
mod sufficiency;

pub use key::{citation_keys, citation_loose_keys, fold_name, key_numbers};
pub use sufficiency::{assess, missing, Evidence};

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
    /// The key of the platform Jurisdiction of a decision (`jurisdictions.taxonomy`),
    /// when its name designates one: `CSJ` and `Cour suprême de justice` share it.
    pub jurisdiction: Option<&'static str>,
    /// The Jurisdiction's name as written, folded.
    pub jurisdiction_name: Option<String>,
    /// The legal order (`CD`, `OHADA`): the specification's `jurisdiction`.
    pub legal_order: Option<&'static str>,
    pub parties: Vec<String>,
    pub sufficiency: Sufficiency,
    /// Family-specific identity key (section 2); `None` when the title does not suffice. Numbers are
    /// written in the form of `key_numbers` and sorted, so `11-002` and `11/002` give one key.
    pub key: Option<String>,
    /// Every key that designates the text: `key`, and for a joint act the key of each number, so a
    /// citation of one number finds it. Empty when `key` is `None`.
    pub keys: Vec<String>,
    /// The keys that name no type: the family, numbers and day only. A citation whose type is wrong or
    /// too coarse is found through them, and accepted only when one text has the key.
    pub loose_keys: Vec<String>,
    /// The title rewritten in one form: type label, `n°`, French date, then the rest as written.
    pub canonical_title: String,
    /// The subject clause as written (« portant … »), when the title has one for the primary act. It is a description,
    /// never part of the identity, so a caller keeps it apart from the title.
    pub subject: Option<String>,
    /// The fields the title lacks to be sufficient, in the names of `identity.basis` (`type`, `number`, `date`, `court`, `parties`); empty when it is sufficient. A hint for
    /// the person who types the title.
    pub missing: Vec<&'static str>,
}

/// What the title says its primary act is about, with its introducer as written (« portant sur l'énergie »): the title from where the identification
/// ends to where the subject ends. A subject that describes a cited act, and a title with no subject, give none.
fn subject_of(rec: &Record) -> Option<String> {
    let clause = rec.subject_clause.as_ref()?;
    let (_, end) = clause.m.span?;
    if clause.applies_to != AppliesTo::Primary || end <= rec.head_end {
        return None;
    }
    let subject = Text::new(&rec.title).slice(rec.head_end, end);
    let subject = subject.trim().trim_start_matches([',', ';']).trim();

    (!subject.is_empty()).then(|| subject.to_owned())
}

fn missing_fields(rec: &Record) -> Vec<&'static str> {
    let document_type = rec
        .primary()
        .and_then(|primary| primary.document_type.value);

    missing(rec.family, document_type, &rec.identity.basis)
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
    let work_type = rec.work_type;
    let jurisdiction_name = rec
        .jurisdiction
        .as_ref()
        .and_then(|c| c.raw.as_deref())
        .map(fold_name);
    let parties: Vec<String> = rec
        .parties
        .iter()
        .filter_map(|p| p.m.raw.as_deref())
        .map(fold_name)
        .collect();
    let keys = match rec.identity.sufficiency {
        Sufficiency::Insufficient => Vec::new(),
        _ => identity_keys(
            rec.family,
            work_type,
            &numbers,
            &case_numbers,
            date.as_deref(),
            rec.jurisdiction_key.or(jurisdiction_name.as_deref()),
            &parties,
            rec.legal_order.value,
        ),
    };
    let key = keys.first().cloned();
    let loose_keys = if keys.is_empty() {
        Vec::new()
    } else {
        title_loose_keys(
            rec.family,
            &numbers,
            &case_numbers,
            date.as_deref(),
            rec.legal_order.value,
        )
    };

    let canonical_title = canonical_title(rec);

    Normalized {
        family: rec.family,
        document_type: primary.and_then(|a| a.document_type.value),
        work_type,
        numbers,
        case_numbers,
        date,
        jurisdiction: rec.jurisdiction_key,
        jurisdiction_name,
        legal_order: rec.legal_order.value,
        parties,
        sufficiency: rec.identity.sufficiency,
        key,
        keys,
        loose_keys,
        canonical_title,
        subject: subject_of(rec),
        missing: missing_fields(rec),
    }
}

/// Numbers typed by hand, such as the numbers of an Identified Work, in the form a key writes them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Identified {
    /// The numbers in the form of `key_numbers`, in their order, each once.
    pub numbers: Vec<String>,
    /// The key of the text when its Work Type is known, as a title of the Congolese order would have it.
    pub key: Option<String>,
    /// Every key that designates the text. Without a Work Type there is none.
    pub keys: Vec<String>,
    /// The keys that name no type, so the text is found by a citation of another type. Without a Work
    /// Type these are the keys of every family a normative act can have.
    pub loose_keys: Vec<String>,
}

/// The identity of numbers typed by hand: a Work Type key when known, the numbers and the day.
pub fn identify(work_type: Option<&str>, numbers: &[String], date: Option<&str>) -> Identified {
    let normalized = key_numbers(numbers);
    let keys = typed_keys(work_type, &normalized, date);
    let loose_keys = typed_loose_keys(work_type, &normalized, date);
    let key = work_type
        .zip(date.filter(|d| d.len() == 10))
        .filter(|_| !normalized.is_empty())
        .map(|(t, d)| {
            identity_key(
                crate::lexicon::family_of_work_type(t).unwrap_or(Family::Other),
                Some(t),
                &normalized,
                &[],
                Some(d),
                None,
                &[],
                Some("CD"),
            )
        });
    Identified {
        numbers: normalized,
        key,
        keys,
        loose_keys,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(ns: &[&str]) -> Vec<String> {
        ns.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn typed_numbers_are_written_as_a_key_writes_them() {
        let a = identify(Some("law"), &numbers(&["11-002"]), Some("2011-01-20"));
        let b = identify(
            Some("law"),
            &numbers(&[" 11/002 ", "11-002"]),
            Some("2011-01-20"),
        );
        assert_eq!(a.numbers, ["11/002"]);
        assert_eq!(
            a.key.as_deref(),
            Some("legislation|law|11/002|2011-01-20|CD")
        );
        // A hyphen between digits is a slash, a hyphen after a letter stays, order and repeats do not matter.
        assert_eq!(a, b);
        let c = identify(
            Some("ministerial-order"),
            &numbers(&["0003/CAB/MIN/AFFET-IR/2017"]),
            Some("2017-10-31"),
        );
        assert_eq!(c.numbers, ["0003/cab/min/affet-ir/2017"]);
    }

    #[test]
    fn a_joint_act_is_found_by_each_of_its_numbers() {
        let joint = identify(
            Some("interministerial-order"),
            &numbers(&["924/CAB", "002/CAB"]),
            Some("2013-08-05"),
        );
        let cited = citation_keys(
            Some("interministerial-order"),
            &numbers(&["924/CAB"]),
            Some("2013-08-05"),
        );
        assert!(joint.keys.iter().any(|k| cited.contains(k)));
        assert_eq!(
            joint.key.as_deref(),
            Some("administrative|interministerial-order|002/cab+924/cab|2013-08-05|CD")
        );
    }

    #[test]
    fn a_citation_of_a_coarser_type_still_finds_the_finer_act() {
        let stored = identify(
            Some("ministerial-order"),
            &numbers(&["12/003"]),
            Some("2020-02-02"),
        );
        let cited = citation_keys(Some("order"), &numbers(&["12/003"]), Some("2020-02-02"));
        assert!(stored.keys.iter().any(|k| cited.contains(k)));
        // Another type with the same number and day is another act.
        let other = identify(Some("decree"), &numbers(&["12/003"]), Some("2020-02-02"));
        assert!(!other.keys.iter().any(|k| cited.contains(k)));
    }

    #[test]
    fn a_text_without_a_type_is_found_through_loose_keys() {
        let stored = identify(None, &numbers(&["12/003"]), Some("2020-02-02"));
        let strict = citation_keys(Some("decree"), &numbers(&["12/003"]), Some("2020-02-02"));
        let loose = citation_loose_keys(Some("decree"), &numbers(&["12/003"]), Some("2020-02-02"));
        assert_eq!(stored.key, None);
        assert!(stored.keys.is_empty());
        assert!(!stored.loose_keys.iter().any(|k| strict.contains(k)));
        assert!(stored.loose_keys.iter().any(|k| loose.contains(k)));
    }

    #[test]
    fn a_citation_of_the_wrong_type_is_found_through_loose_keys_only() {
        // « loi n° 22/008 » cites what the corpus holds as an ordonnance-loi.
        let stored = identify(
            Some("ordinance-law"),
            &numbers(&["22/008"]),
            Some("2022-02-25"),
        );
        let strict = citation_keys(Some("law"), &numbers(&["22/008"]), Some("2022-02-25"));
        let loose = citation_loose_keys(Some("law"), &numbers(&["22/008"]), Some("2022-02-25"));
        assert!(!stored.keys.iter().any(|k| strict.contains(k)));
        assert!(stored.loose_keys.iter().any(|k| loose.contains(k)));
    }

    #[test]
    fn a_bare_arrete_is_found_by_the_arrete_it_cites() {
        // « Arrêté n° … » is the plain `order`, which names no finer type.
        let stored = identify(
            Some("order"),
            &numbers(&["081/CAB/MIN/ENRH/18"]),
            Some("2018-12-27"),
        );
        let cited = citation_keys(
            Some("order"),
            &numbers(&["081/CAB/MIN/ENRH/18"]),
            Some("2018-12-27"),
        );
        let loose = citation_loose_keys(
            Some("order"),
            &numbers(&["081/CAB/MIN/ENRH/18"]),
            Some("2018-12-27"),
        );
        assert!(stored.keys.iter().any(|k| cited.contains(k)));
        assert!(!loose.is_empty());
    }

    #[test]
    fn a_decision_is_found_by_its_number_and_day_without_its_court() {
        let title = crate::title::parse_title(
            "Arrêt N° 034/2021 du 25 février 2021 - Société X c/ Y",
            &crate::title::Options {
                jurisdiction: Some("Cour Commune de Justice et d'Arbitrage".into()),
                work_kind: Some("case-law".into()),
                ..Default::default()
            },
        );
        let stored = normalize(&title);
        let loose = citation_loose_keys(
            Some("court-ruling"),
            &numbers(&["034/2021"]),
            Some("2021-02-25"),
        );
        // The strict key names the court, which a citation does not; the loose key does not.
        assert!(citation_keys(
            Some("court-ruling"),
            &numbers(&["034/2021"]),
            Some("2021-02-25")
        )
        .is_empty());
        assert!(stored.loose_keys.iter().any(|k| loose.contains(k)));
        // A normative act of the same number and day is another family.
        let law = citation_loose_keys(Some("law"), &numbers(&["034/2021"]), Some("2021-02-25"));
        assert!(!stored.loose_keys.iter().any(|k| law.contains(k)));
    }

    #[test]
    fn nothing_to_match_on_gives_no_key() {
        assert!(identify(Some("law"), &numbers(&["1"]), None)
            .keys
            .is_empty());
        assert!(identify(Some("law"), &[], Some("2013-08-05"))
            .keys
            .is_empty());
        assert!(citation_keys(Some("law"), &numbers(&["1"]), Some("2013-08")).is_empty());
        assert!(citation_keys(None, &numbers(&["1"]), Some("2013-08-05")).is_empty());
    }

    #[test]
    fn names_fold() {
        assert_eq!(fold_name("Conseil d’État"), "conseil d etat");
    }
}
