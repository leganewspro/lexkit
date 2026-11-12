//! Identity of the act a title names: which fields single it out (rule U6),
//! and the normalised form two titles of the same work share (rule U2).
//!
//! `sufficiency::assess` decides `identity.basis` and `identity.sufficiency` of
//! a record. `Normalized` is the matcher's input: a family-specific identity
//! key, the fingerprint the platform gives an Identified Work, and a canonical
//! title. Neither decides that two titles are the same work; that stays a
//! matcher decision (section 1).

use crate::identity::canonical::canonical_title;
use crate::identity::key::identity_key;
use crate::lexicon::Family;
use crate::record::{Act, Record, ReferenceKind, Sufficiency};
use serde::Serialize;

mod canonical;
mod key;
mod sufficiency;

pub use key::{fingerprint_numbers, fold_name, platform_fingerprint};
pub use sufficiency::{assess, Evidence};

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
    /// Family-specific identity key (section 2); `None` when the title does not suffice.
    pub key: Option<String>,
    /// The platform's Identified Work fingerprint: sorted lower-case numbers and the day.
    pub fingerprint: Option<String>,
    /// The title rewritten in one form: type label, `n°`, French date, then the rest as written.
    pub canonical_title: String,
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
    let day = primary.and_then(Act::day);

    let key = match rec.identity.sufficiency {
        Sufficiency::Insufficient => None,
        _ => Some(identity_key(
            rec.family,
            work_type,
            &numbers,
            &case_numbers,
            date.as_deref(),
            rec.jurisdiction_key.or(jurisdiction_name.as_deref()),
            &parties,
            rec.legal_order.value,
        )),
    };

    let canonical_title = canonical_title(rec);

    Normalized {
        family: rec.family,
        document_type: primary.and_then(|a| a.document_type.value),
        work_type,
        fingerprint: platform_fingerprint(&numbers, day),
        numbers,
        case_numbers,
        date,
        jurisdiction: rec.jurisdiction_key,
        jurisdiction_name,
        legal_order: rec.legal_order.value,
        parties,
        sufficiency: rec.identity.sufficiency,
        key,
        canonical_title,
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
        // A hyphen between digits is a slash; a hyphen after a letter stays.
        assert_eq!(
            platform_fingerprint(&["11-002"], Some("2011-01-20")).as_deref(),
            Some("11/002|2011-01-20")
        );
        assert_eq!(
            platform_fingerprint(&["11-002"], Some("2011-01-20")),
            platform_fingerprint(&["11/002"], Some("2011-01-20"))
        );
        assert_eq!(
            platform_fingerprint(&["0003/CAB/MIN/AFFET-IR/2017"], Some("2017-10-31")).as_deref(),
            Some("0003/cab/min/affet-ir/2017|2017-10-31")
        );
        assert_eq!(platform_fingerprint(&["1"], None), None);
        assert_eq!(platform_fingerprint::<&str>(&[], Some("2013-08-05")), None);
    }

    #[test]
    fn names_fold() {
        assert_eq!(fold_name("Conseil d’État"), "conseil d etat");
    }
}
