//! The head of a title: its Jurisdiction, the primary act's document type, numbers and dates.

use super::Options;
use crate::lexicon::Family;
use crate::reading::date::parse_dated_by;
use crate::reading::document_type::{match_type, TypeContext};
use crate::reading::judicial::{decision_after_parties, parties_in, party_segment};
use crate::reading::jurisdiction::{jurisdiction_from_hint, jurisdiction_prefix};
use crate::reading::reference::{build, case_number_after_qualifier, case_number_at};
use crate::reading::zone::{assemble, parse_zone, Zone};
use crate::record::{Act, DocumentTypeMention, Mention, Party, ReferenceKind, Role, Scheme, Span};
use crate::text::Text;

/// What the head of the title gave: the Jurisdiction of a decision, the primary
/// act's document type, its identification zone, and for a decision its case number and parties.
pub(crate) struct Head {
    /// The Jurisdiction a decision names, or the corpus names beside it.
    pub(crate) jurisdiction: Option<Mention>,
    /// The key of the catalogued Jurisdiction, when its name designates one.
    pub(crate) jurisdiction_key: Option<&'static str>,
    /// The legal order (`CD`, `OHADA`).
    pub(crate) legal_order: &'static str,
    pub(crate) primary_type: Option<DocumentTypeMention>,
    pub(crate) zone: Zone,
    pub(crate) case_number: Option<Span>,
    pub(crate) parties: Vec<Party>,
    pub(crate) judicial: bool,
}

impl Head {
    /// Read the head, as a judicial title or as a normative one.
    pub(crate) fn read(t: &Text, opts: &Options) -> Head {
        let start = t.skip_ws(0);
        if looks_judicial(t, opts, start) {
            read_judicial(t, start, opts)
        } else {
            read_normative(t, start)
        }
    }

    /// The primary act `a1`, and whether each of its numbers carries its own date.
    pub(crate) fn primary_act(&self, t: &Text) -> (Act, bool) {
        let scheme = self.judicial.then_some(Scheme::Judicial);
        let assembled = assemble(t, self.zone.clone(), ReferenceKind::Number, scheme);
        let mut references = assembled.references;
        if let Some(c) = self.case_number {
            let mut r = build(t, c, ReferenceKind::CaseNumber, Some(Scheme::Judicial));
            r.m.note = Some("Identifies a proceeding, not a decision.".into());
            references.push(r);
        }
        let act = Act {
            act_id: "a1".into(),
            role: Role::Primary,
            relations: vec![],
            relation_span: None,
            document_type: self
                .primary_type
                .clone()
                .unwrap_or_else(DocumentTypeMention::unknown),
            references,
            date: assembled.date,
        };
        (act, assembled.multi_date)
    }
}

fn looks_judicial(t: &Text, opts: &Options, start: usize) -> bool {
    opts.work_kind.as_deref() == Some("case-law")
        || opts.jurisdiction.is_some()
        || jurisdiction_prefix(t, start).is_some()
        || case_number_at(t, start).is_some()
        || match_type(t, start, TypeContext::Normative)
            .is_some_and(|d| d.family == Family::Judicial)
        || decision_after_parties(t, start).is_some_and(|d| d.m.start() != Some(start))
}

fn read_normative(t: &Text, start: usize) -> Head {
    let primary_type = match_type(t, start, TypeContext::Normative);
    let zone_start = primary_type
        .as_ref()
        .and_then(|d| d.m.end())
        .unwrap_or(start);
    Head {
        jurisdiction: None,
        jurisdiction_key: None,
        legal_order: "CD",
        zone: parse_zone(t, zone_start),
        primary_type,
        case_number: None,
        parties: Vec::new(),
        judicial: false,
    }
}

/// The end of a list of rolls (`Rôle Pénal 839 / Rôle Pénal 4719`) that starts
/// with the roll ending at `e`, then the separators after it.
fn roll_list_end(t: &Text, mut e: usize) -> usize {
    loop {
        let q = t.skip_ws(e);
        if t.at(q) != Some('/') {
            return t.skip_ws_punct(e);
        }
        match case_number_at(t, t.skip_ws(q + 1)) {
            Some((_, next)) => e = next,
            None => return t.skip_ws_punct(e),
        }
    }
}

fn read_judicial(t: &Text, start: usize, opts: &Options) -> Head {
    let (reading, from) = match jurisdiction_prefix(t, start) {
        Some((reading, rest)) => (Some(reading), rest),
        None => (
            opts.jurisdiction
                .as_deref()
                .and_then(jurisdiction_from_hint),
            start,
        ),
    };
    let legal_order = reading.as_ref().map_or("CD", |r| r.legal_order());
    let jurisdiction_key = reading.as_ref().and_then(|r| r.jurisdiction).map(|j| j.key);
    let jurisdiction = reading.map(|r| r.mention);

    let mut parties = Vec::new();
    let mut leading_roll = None;
    // The decision opens the title, or follows the parties.
    let primary_type = match match_type(t, from, TypeContext::Judicial) {
        Some(dt) => Some(dt),
        None => {
            let dt = decision_after_parties(t, from);
            if let Some(d) = &dt {
                // `Rôle Pénal 839 / Rôle Pénal 4719 -M. A C/ M.P -ARRET du …`: the
                // roll that opens the title is the case number, not a party.
                leading_roll = case_number_at(t, from);
                let parties_from = leading_roll.map_or(from, |(_, e)| roll_list_end(t, e));
                parties = parties_in(t, parties_from, d.m.start().unwrap_or(from));
            }
            dt
        }
    };
    let after_type = primary_type
        .as_ref()
        .and_then(|d| d.m.end())
        .unwrap_or(from);

    // A roll may follow the decision word (`Arrêt R.Const.1699`) or stand alone.
    let p = t.skip_ws(after_type);
    let roll_after_type = case_number_after_qualifier(t, p);
    let case_number = roll_after_type.or(leading_roll);
    let zone = match roll_after_type {
        Some((_, e)) => {
            let mut z = parse_zone(t, e);
            if let Some((d, de)) = (z.dates.is_empty()).then(|| parse_dated_by(t, e)).flatten() {
                z.dates.push((None, d));
                z.end = de;
            }
            z
        }
        None if primary_type.is_some() => parse_zone(t, after_type),
        None => Zone {
            refs: vec![],
            dates: vec![],
            end: from,
        },
    };
    if parties.is_empty() {
        let tail = t.skip_ws_punct(zone.end);
        if let Some((s, e)) = party_segment(t, tail, t.len()) {
            parties = parties_in(t, s, e);
        }
    }
    Head {
        jurisdiction,
        jurisdiction_key,
        legal_order,
        primary_type,
        zone,
        case_number,
        parties,
        judicial: true,
    }
}
