//! Identity basis and sufficiency of a record (section 2, rule U6).

use crate::lexicon::IdentityFamily;
use crate::record::{Act, Identity, IdentityField, ReferenceKind, Status, Sufficiency};

/// What a parsed title offers to identify its primary act.
pub struct Evidence<'a> {
    pub family: IdentityFamily,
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
    let value = primary.document_type.reading.value;
    let has_type = primary.document_type.reading.value.is_some();
    let has = |k: ReferenceKind| primary.references.iter().any(|r| r.kind == k);
    let has_number = has(ReferenceKind::Number);
    let has_case = has(ReferenceKind::CaseNumber);
    let has_sequence = has(ReferenceKind::SequenceNumber);
    let has_parent = value == Some("avenant") && has_related;
    let any_date = primary.date.m.status != Status::Absent
        || primary.references.iter().any(|r| r.date.is_some());
    let judicial = family == IdentityFamily::Judicial;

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
        IdentityFamily::Judicial if has_jurisdiction && has_number && any_date => {
            Sufficiency::Sufficient
        }
        IdentityFamily::Judicial if has_number || has_case => Sufficiency::Partial,
        IdentityFamily::Judicial => Sufficiency::Insufficient,
        IdentityFamily::Unnumbered if value == Some("constitution") && any_date => {
            Sufficiency::Sufficient
        }
        IdentityFamily::Agreement if has_type && has_parties && any_date => Sufficiency::Sufficient,
        IdentityFamily::Agreement if has_number || (has_type && has_parties) => {
            Sufficiency::Partial
        }
        IdentityFamily::Agreement => Sufficiency::Insufficient,
        _ if has_type && has_number && any_date => Sufficiency::Sufficient,
        _ if has_number && (has_type || any_date) => Sufficiency::Partial,
        _ if has_type && any_date => Sufficiency::Partial,
        _ => Sufficiency::Insufficient,
    };
    Identity { basis, sufficiency }
}

/// The fields a title lacks to be sufficient, in the names of `identity.basis`: what an editor must add. A title that is already sufficient lacks none. The fields are those
/// the rule of `assess` asks for each family: a type, a number and a day for a normative act; the court, a number and a day for a decision; a type, the parties and a day
/// for an agreement; a day for a constitution. A title with no primary act lacks the type, the number and the day.
pub fn missing(
    family: IdentityFamily,
    document_type: Option<&str>,
    basis: &[IdentityField],
) -> Vec<&'static str> {
    let wanted: &[(IdentityField, &'static str)] = match family {
        IdentityFamily::Judicial => &[
            (IdentityField::Jurisdiction, "court"),
            (IdentityField::Number, "number"),
            (IdentityField::Date, "date"),
        ],
        IdentityFamily::Unnumbered if document_type == Some("constitution") => {
            &[(IdentityField::Date, "date")]
        }
        IdentityFamily::Unnumbered => &[],
        IdentityFamily::Agreement => &[
            (IdentityField::Type, "type"),
            (IdentityField::Parties, "parties"),
            (IdentityField::Date, "date"),
        ],
        _ => &[
            (IdentityField::Type, "type"),
            (IdentityField::Number, "number"),
            (IdentityField::Date, "date"),
        ],
    };

    wanted
        .iter()
        .filter(|(field, _)| !basis.contains(field))
        .map(|(_, name)| *name)
        .collect()
}
