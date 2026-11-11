//! Identity basis and sufficiency of a record (section 2, rule U6).

use crate::lexicon::Family;
use crate::record::{Act, Identity, IdentityField, ReferenceKind, Status, Sufficiency};

/// What a parsed title offers to identify its primary act.
pub struct Evidence<'a> {
    pub family: Family,
    pub primary: &'a Act,
    /// The title names other acts (for an avenant, its parent contract).
    pub has_related: bool,
    /// The title or the corpus names the decision's Jurisdiction.
    pub has_jurisdiction: bool,
    pub has_parties: bool,
}

/// Identity basis and sufficiency of a record (section 2, rule U6).
pub fn assess(evidence: &Evidence) -> Identity {
    let Evidence {
        family,
        primary,
        has_related,
        has_jurisdiction,
        has_parties,
    } = *evidence;
    let value = primary.document_type.value;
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
        (has_type && !judicial, IdentityField::Type),
        (has_number, IdentityField::Number),
        (has_case, IdentityField::CaseNumber),
        (has_sequence, IdentityField::SequenceNumber),
        (has_parent, IdentityField::ParentContract),
        (has_parties, IdentityField::Parties),
        (any_date, IdentityField::Date),
        (judicial && has_jurisdiction, IdentityField::Jurisdiction),
    ] {
        if present {
            basis.push(field);
        }
    }
    basis.push(IdentityField::LegalOrder);

    let sufficiency = match family {
        Family::Judicial if has_jurisdiction && has_number && any_date => Sufficiency::Sufficient,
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
