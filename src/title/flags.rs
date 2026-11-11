//! The structural flags of a record (section 4).

use crate::reading::reference::has_embedded_date;
use crate::record::{Act, Flag, ReferenceKind, Status};
use crate::text::Text;

/// Words of a title that say what kind of publication it is.
const MENTIONS: &[(&str, Flag)] = &[
    ("version consolidee", Flag::ConsolidatedMention),
    ("texte consolide", Flag::ConsolidatedMention),
    ("coordonne", Flag::ConsolidatedMention),
    ("republication", Flag::RepublicationMention),
    ("rectificatif", Flag::CorrigendumMention),
    ("erratum", Flag::CorrigendumMention),
    ("corrigendum", Flag::CorrigendumMention),
];

/// The flags a record collects, each once, in the order they are found.
#[derive(Default)]
pub(crate) struct Flags(Vec<Flag>);

impl Flags {
    /// The flags of a title, given its acts (primary first), whether each
    /// primary number carries its own date, and whether no document type was read.
    pub(crate) fn collect(t: &Text, acts: &[Act], multi_date: bool, no_type: bool) -> Flags {
        let mut flags = Flags::default();
        let primary = &acts[0];
        let numbers = primary
            .references
            .iter()
            .filter(|r| r.kind == ReferenceKind::Number)
            .count();
        if numbers > 1 {
            flags.set(Flag::MultiNumber);
        }
        if multi_date {
            flags.set(Flag::MultiDate);
        }
        let all_refs = || acts.iter().flat_map(|a| &a.references);
        if all_refs().any(|r| has_embedded_date(r.m.raw.as_deref().unwrap_or(""))) {
            flags.set(Flag::EmbeddedDateInNumber);
        }
        if acts.len() > 1 {
            flags.set(Flag::CitesOtherActs);
        }
        if primary.references.is_empty() {
            flags.set(Flag::NoNumber);
        }
        let any_date = primary.date.m.status != Status::Absent
            || primary.references.iter().any(|r| r.date.is_some());
        if !any_date {
            flags.set(Flag::NoDate);
        }
        if all_refs().any(|r| r.m.status == Status::OcrSuspected) {
            flags.set(Flag::MalformedReference);
            flags.set(Flag::OcrNoise);
        }
        if acts.iter().any(|a| a.date.m.status == Status::OcrSuspected) {
            flags.set(Flag::OcrNoise);
        }
        if t.find_folded(0, "en sigle").is_some() {
            flags.set(Flag::SigleClause);
        }
        let trimmed = t.slice(0, t.trim_end(0, t.len()));
        if trimmed.ends_with("...") || trimmed.ends_with('…') {
            flags.set(Flag::TruncatedTitle);
        }
        for (needle, f) in MENTIONS {
            if t.find_folded(0, needle).is_some() {
                flags.set(*f);
            }
        }
        if no_type && primary.references.is_empty() {
            flags.set(Flag::Unparseable);
            flags.set(Flag::NeedsAdjudication);
        }
        if primary.date.m.status == Status::Ambiguous {
            flags.set(Flag::NeedsAdjudication);
        }
        flags
    }

    pub(crate) fn has(&self, f: Flag) -> bool {
        self.0.contains(&f)
    }

    pub(crate) fn into_vec(self) -> Vec<Flag> {
        self.0
    }

    fn set(&mut self, f: Flag) {
        if !self.has(f) {
            self.0.push(f);
        }
    }
}
