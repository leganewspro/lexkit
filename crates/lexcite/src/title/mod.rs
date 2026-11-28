//! Title parser: a small deterministic state machine over one title.
//!
//! ```text
//! normative:  type  refs+dates  ( operator  type  refs+dates )*  [introducer subject]
//! judicial:   [jurisdiction :]  ( decision refs+dates | parties decision refs+dates | roll )  [- parties | description]
//! ```
//!
//! The primary act is the first act named (rule G1). Numbers joined by
//! `et n°` before any operator are primary (G2). A `du <date>` attaches to
//! the nearest preceding number (G3). Anything after an operator is a
//! related act, and a subject that follows a related act describes it (G8).
//! The parser reads the title alone: a CSV date is copied for audit and never
//! fills a field, and a Jurisdiction hint fills only the Jurisdiction the title omits.
//!
//! `parse_title` coordinates; each step owns one part of the reading:
//! [`Head`] reads the Jurisdiction and the primary act, [`Tail`] what follows it,
//! `agreement` the parties of an agreement, and [`Flags`] the structural flags.

mod agreement;
mod flags;
mod head;
mod tail;
mod work_type;

use crate::identity::{assess, Evidence};
use crate::lexicon::IdentityFamily;
use crate::record::{ActIds, Annotation, Flag, LegalOrder, Origin, Provenance, Record, Status};
use crate::text::Text;
use flags::Flags;
use head::Head;
use tail::Tail;

/// Where a record comes from, and what the corpus knows beside the title.
#[derive(Debug, Clone)]
pub struct Options {
    pub record_id: String,
    pub dataset: String,
    pub origin: Origin,
    pub row: Option<u64>,
    /// The corpus date of the row, copied for audit only (section 1).
    pub csv_date: Option<String>,
    /// The Jurisdiction the corpus files the Work under, when the title omits it.
    pub jurisdiction: Option<String>,
    /// The Work Kind (`case-law`, `normative-act`), when known.
    pub work_kind: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            record_id: "t00001".into(),
            dataset: "drc-legal-ner".into(),
            origin: Origin::UserSupplied,
            row: None,
            csv_date: None,
            jurisdiction: None,
            work_kind: None,
        }
    }
}

pub const ANNOTATOR: &str = concat!("lexcite/", env!("CARGO_PKG_VERSION"));

/// Parse one title into a record of Annotation Specification v1.
pub fn parse_title(title: &str, opts: &Options) -> Record {
    let t = Text::new(title);
    let mut ids = ActIds::default();

    let head = Head::read(&t, opts);
    let (primary, multi_date) = head.primary_act(&t);
    let mut acts = vec![primary];
    let tail = Tail::read(&t, &head, &mut acts[0], &mut ids);
    acts.extend(tail.related);
    let mut subject = tail.subject;
    let mut parties = head.parties;

    let family = if head.judicial {
        IdentityFamily::Judicial
    } else {
        head.primary_type
            .as_ref()
            .map_or(IdentityFamily::Unknown, |d| d.reading.family)
    };

    // Agreements: `entre A et B` names the parties, not a subject.
    if family == IdentityFamily::Agreement {
        if let Some(ps) = subject.as_ref().and_then(|s| agreement::parties(&t, s)) {
            parties = ps;
            subject = None;
        }
    }

    let flags = Flags::collect(&t, &acts, multi_date, head.primary_type.is_none());
    let identity = assess(&Evidence {
        family,
        primary: &acts[0],
        has_related: acts.len() > 1,
        has_jurisdiction: head.jurisdiction.is_some(),
        has_parties: !parties.is_empty(),
    });
    let unparseable = flags.has(Flag::Unparseable);
    let work_type = work_type::filed_work_type(
        &t,
        family,
        &acts[0],
        head.jurisdiction.as_ref(),
        head.jurisdiction_key,
    );

    Record {
        spec_version: crate::SPEC_VERSION,
        record_id: opts.record_id.clone(),
        provenance: Provenance {
            dataset: opts.dataset.clone(),
            origin: opts.origin,
            row: opts.row,
            csv_date: opts.csv_date.clone(),
        },
        title: title.to_string(),
        family,
        legal_order: LegalOrder {
            value: Some(head.legal_order),
            status: Status::Inferred,
            span: None,
        },
        jurisdiction: head.jurisdiction,
        acts: if unparseable { vec![] } else { acts },
        subject_clause: subject,
        parties,
        identity,
        flags: flags.into_vec(),
        annotation: Annotation {
            annotator: ANNOTATOR.to_string(),
            review_status: "draft",
        },
        head_end: tail.head_end,
        jurisdiction_key: head.jurisdiction_key,
        work_type,
    }
}
