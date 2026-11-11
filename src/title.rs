//! Title parser: a small deterministic state machine over one title.
//!
//! ```text
//! normative:  type  refs+dates  ( operator  type  refs+dates )*  [introducer subject]
//! judicial:   [court :]  ( decision refs+dates | parties decision refs+dates | roll )  [- parties | description]
//! ```
//!
//! The primary act is the first act named (rule G1). Numbers joined by
//! `et n°` before any operator are primary (G2). A `du <date>` attaches to
//! the nearest preceding number (G3). Anything after an operator is a
//! related act, and a subject that follows a related act describes it (G8).
//! The parser reads the title alone: a CSV date is copied for audit and never
//! fills a field, and a court hint fills only the court the title omits.

use crate::acts::{
    assemble, embedded_operator, match_type, parse_ops, parse_related, parse_zone, KindContext,
    Zone,
};
use crate::date::parse_dated_by;
use crate::identity;
use crate::judicial::{
    court_from_hint, court_prefix, decision_after_parties, parties_in, party_segment,
};
use crate::lexicon::{Family, INTRODUCERS};
use crate::model::*;
use crate::reference::{build, case_number_at, has_embedded_date, prefix_at};
use crate::text::Text;

/// Where a record comes from, and what the corpus knows beside the title.
#[derive(Debug, Clone)]
pub struct Options {
    pub record_id: String,
    pub dataset: String,
    pub origin: Origin,
    pub row: Option<u64>,
    /// The corpus date of the row, copied for audit only (section 1).
    pub csv_date: Option<String>,
    /// The court the corpus files the Work under, when the title omits it.
    pub court: Option<String>,
    /// The platform Work Kind (`case-law`, `normative-act`), when known.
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
            court: None,
            work_kind: None,
        }
    }
}

pub const ANNOTATOR: &str = concat!("legal-titles/", env!("CARGO_PKG_VERSION"));

fn is_introducer_at(t: &Text, p: usize) -> Option<usize> {
    let w = t.words_from(p, 1).into_iter().next()?;
    (w.start == t.skip_ws(p) && INTRODUCERS.contains(&w.folded.as_str())).then_some(w.end)
}

/// The end of the introducer at `p`, joined verbs included: « modifiant et
/// complétant », « fixant, déterminant » are one introducer, left out of the subject.
fn intro_at(t: &Text, p: usize) -> Option<usize> {
    let mut end = is_introducer_at(t, p)?;
    loop {
        let q = t.skip_ws(end);
        let after_join = if t.at(q) == Some(',') {
            Some(q + 1)
        } else {
            t.word_is(q, "et")
        };
        match after_join.and_then(|j| is_introducer_at(t, j)) {
            Some(e) => end = e,
            None => return Some(end),
        }
    }
}

fn subject_from(t: &Text, s: usize, e: usize, applies_to: AppliesTo) -> Option<Subject> {
    let e = t.trim_end(s, e);
    (e > s).then(|| Subject {
        m: Mention::clear(t, s, e),
        applies_to,
    })
}

/// The flags a record collects, each once, in the order they are found.
#[derive(Default)]
struct Flags(Vec<&'static str>);

impl Flags {
    fn set(&mut self, f: &'static str) {
        if !self.0.contains(&f) {
            self.0.push(f);
        }
    }
}

/// What the head of the title gave: the primary act and where its identification ends.
struct Head {
    court: Option<Mention>,
    jurisdiction: &'static str,
    primary_type: Option<DocType>,
    zone: Zone,
    case_number: Option<Span>,
    parties: Vec<Party>,
    judicial: bool,
}

fn looks_judicial(t: &Text, opts: &Options, start: usize) -> bool {
    opts.work_kind.as_deref() == Some("case-law")
        || opts.court.is_some()
        || court_prefix(t, start).is_some()
        || case_number_at(t, start).is_some()
        || match_type(t, start, KindContext::Normative)
            .is_some_and(|d| d.family == Family::Judicial)
        || decision_after_parties(t, start).is_some_and(|d| d.m.start() != Some(start))
}

fn read_normative_head(t: &Text, start: usize) -> Head {
    let primary_type = match_type(t, start, KindContext::Normative);
    let zone_start = primary_type
        .as_ref()
        .and_then(|d| d.m.end())
        .unwrap_or(start);
    Head {
        court: None,
        jurisdiction: "CD",
        zone: parse_zone(t, zone_start),
        primary_type,
        case_number: None,
        parties: Vec::new(),
        judicial: false,
    }
}

fn read_judicial_head(t: &Text, start: usize, opts: &Options) -> Head {
    let (mut court, mut jurisdiction, mut from) = (None, "CD", start);
    if let Some((c, m, rest)) = court_prefix(t, start) {
        court = Some(m);
        jurisdiction = c.jurisdiction;
        from = rest;
    } else if let Some((c, m)) = opts.court.as_deref().and_then(court_from_hint) {
        court = Some(m);
        jurisdiction = c.jurisdiction;
    }

    let mut parties = Vec::new();
    // The decision opens the title, or follows the parties.
    let primary_type = match match_type(t, from, KindContext::Judicial) {
        Some(dt) => Some(dt),
        None => {
            let dt = decision_after_parties(t, from);
            if let Some(d) = &dt {
                parties = parties_in(t, from, d.m.start().unwrap_or(from));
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
    let case_number = case_number_at(t, p);
    let zone = match case_number {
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
        court,
        jurisdiction,
        primary_type,
        zone,
        case_number,
        parties,
        judicial: true,
    }
}

/// Parse one title into a record of Annotation Specification v1.
pub fn parse_title(title: &str, opts: &Options) -> Record {
    let t = Text::new(title);
    let mut flags = Flags::default();
    let start = t.skip_ws(0);
    let mut next_id = 1usize;

    let head = if looks_judicial(&t, opts, start) {
        read_judicial_head(&t, start, opts)
    } else {
        read_normative_head(&t, start)
    };
    let Head {
        court,
        jurisdiction,
        primary_type,
        zone,
        case_number,
        mut parties,
        judicial,
    } = head;

    let zone_end = zone.end;
    let scheme = judicial.then_some(Scheme::Judicial);
    let assembled = assemble(&t, zone, ReferenceKind::Number, scheme);
    let mut refs = assembled.references;
    let act_date = assembled.date;
    if let Some(c) = case_number {
        let mut r = build(&t, c, ReferenceKind::CaseNumber, Some(Scheme::Judicial));
        r.m.note = Some("Identifies a proceeding, not a decision.".into());
        refs.push(r);
    }

    let mut acts = vec![Act {
        act_id: "a1".into(),
        role: Role::Primary,
        relations: vec![],
        relation_span: None,
        document_type: primary_type.clone().unwrap_or_else(DocType::unknown),
        references: refs,
        date: act_date,
    }];

    let value = primary_type.as_ref().and_then(|d| d.value);
    let mut subject = None;
    let mut head_end = zone_end;

    if value == Some("avenant") {
        if let Some((parent, end)) = parent_contract(&t, zone_end, &mut next_id) {
            for r in acts[0].references.iter_mut() {
                r.kind = ReferenceKind::SequenceNumber;
                r.scheme = Scheme::Other;
            }
            acts.push(parent);
            head_end = end;
        }
    } else if judicial {
        // What follows the decision is its description; the parties were read already.
        let p = t.skip_ws_punct(zone_end);
        let party_spans: Vec<Span> = parties.iter().filter_map(|x| x.m.span).collect();
        let description_end = party_spans
            .iter()
            .filter(|(s, _)| *s >= p)
            .map(|(s, _)| *s)
            .min()
            .unwrap_or(t.len());
        // `… - Affaire X c. Y`: the description stops at the dash before the parties.
        let cut = (p..description_end)
            .rev()
            .find(|&j| {
                matches!(t.chars[j], '-' | '–' | '—') && t.at(j.wrapping_sub(1)) == Some(' ')
            })
            .filter(|_| description_end < t.len())
            .unwrap_or(description_end);
        let e = t.trim_end_punct(p, cut);
        if e > p {
            subject = subject_from(&t, p, e, AppliesTo::Primary);
        }
    } else {
        let p = t.skip_ws_punct(zone_end);
        // An operator names a relation only when an act follows it. Otherwise
        // (« portant création du comité… ») its first word opens the subject.
        let cited = parse_ops(&t, p)
            .map(|(rels, span, after)| parse_related(&t, rels, span, after, &mut next_id))
            .filter(|(related, _)| !related.is_empty());
        if let Some((related, end)) = cited {
            acts.extend(related);
            let q = t.skip_ws_punct(end);
            if let Some(ie) = intro_at(&t, q) {
                subject = subject_from(&t, t.skip_ws(ie), t.len(), AppliesTo::Related);
            }
        } else if let Some(ie) = intro_at(&t, p) {
            let s = t.skip_ws(ie);
            match embedded_operator(&t, s) {
                Some((cut, op)) => {
                    subject = subject_from(&t, s, cut, AppliesTo::Primary);
                    if let Some((rels, span, after)) = parse_ops(&t, op) {
                        let (related, _) = parse_related(&t, rels, span, after, &mut next_id);
                        acts.extend(related);
                    }
                }
                None => subject = subject_from(&t, s, t.len(), AppliesTo::Primary),
            }
        } else if p < t.len() {
            subject = subject_from(&t, p, t.len(), AppliesTo::Primary).map(|mut s| {
                s.m.status = Status::Ambiguous;
                s.m.note = Some("No introducer word; boundary uncertain.".into());
                s
            });
        }
    }

    let family = if judicial {
        Family::Judicial
    } else {
        primary_type.as_ref().map_or(Family::Unknown, |d| d.family)
    };

    // Agreements: `entre A et B` names the parties, not a subject.
    if family == Family::Agreement {
        if let Some(ps) = subject.as_ref().and_then(|s| agreement_parties(&t, s)) {
            parties = ps;
            subject = None;
        }
    }

    collect_flags(
        &t,
        &acts,
        assembled.multi_date,
        primary_type.is_none(),
        &mut flags,
    );
    let unparseable = flags.0.contains(&"unparseable");
    let identity = identity::assess(
        family,
        &acts[0],
        value,
        acts.len() > 1,
        court.is_some(),
        !parties.is_empty(),
    );

    Record {
        spec_version: crate::SPEC_VERSION,
        record_id: opts.record_id.clone(),
        source: Source {
            dataset: opts.dataset.clone(),
            origin: opts.origin,
            row: opts.row,
            csv_date: opts.csv_date.clone(),
        },
        title: title.to_string(),
        family,
        jurisdiction: Jurisdiction {
            value: Some(jurisdiction),
            status: Status::Inferred,
            span: None,
        },
        court,
        acts: if unparseable { vec![] } else { acts },
        subject,
        parties,
        identity,
        flags: flags.0,
        annotation: Annotation {
            annotator: ANNOTATOR.to_string(),
            review_status: "draft",
        },
        head_end,
    }
}

/// An avenant's parent contract (`Avenant n°1 au contrat … n°010/11`), a related act it amends.
fn parent_contract(t: &Text, zone_end: usize, next_id: &mut usize) -> Option<(Act, usize)> {
    let p = t.skip_ws_punct(zone_end);
    let q = t
        .word_is(p, "au")
        .or_else(|| t.word_is(p, "aux"))
        .or_else(|| {
            t.word_is(p, "a")
                .map(|e| crate::acts::skip_determiners(t, e))
        })?;
    let dt = match_type(t, q, KindContext::Normative).filter(|d| {
        matches!(
            d.value,
            Some("contrat" | "convention" | "accord" | "protocole_accord")
        )
    })?;
    let type_end = dt.m.end()?;
    let numbered = (type_end..t.len()).find(|&i| prefix_at(t, i).is_some());
    let zone = parse_zone(t, numbered.unwrap_or(type_end));
    let end = zone.end;
    let a = assemble(t, zone, ReferenceKind::Number, None);
    *next_id += 1;
    let act = Act {
        act_id: format!("a{next_id}"),
        role: Role::Related,
        relations: vec![Relation {
            spec: "amends",
            relation_type: "amends",
        }],
        relation_span: None,
        document_type: dt,
        references: a.references,
        date: a.date,
    };
    Some((act, end))
}

fn agreement_parties(t: &Text, s: &Subject) -> Option<Vec<Party>> {
    let (ss, se) = s.m.span?;
    let e = t.word_is(ss, "entre")?;
    let ps = t.skip_ws(e);
    let mut i = ps;
    while i < se {
        if let Some(we) = t.word_end(i) {
            if t.folded(i, we) == "et" {
                let s2 = t.skip_ws(we);
                return Some(vec![
                    Party {
                        m: Mention::clear(t, ps, t.trim_end(ps, i)),
                        party_role: PartyRole::Signatory,
                    },
                    Party {
                        m: Mention::clear(t, s2, se),
                        party_role: PartyRole::Signatory,
                    },
                ]);
            }
            i = we;
        } else {
            i += 1;
        }
    }
    None
}

fn collect_flags(t: &Text, acts: &[Act], multi_date: bool, no_type: bool, flags: &mut Flags) {
    let primary = &acts[0];
    let numbers = primary
        .references
        .iter()
        .filter(|r| r.kind == ReferenceKind::Number)
        .count();
    if numbers > 1 {
        flags.set("multi_number");
    }
    if multi_date {
        flags.set("multi_date");
    }
    let all_refs = || acts.iter().flat_map(|a| &a.references);
    if all_refs().any(|r| has_embedded_date(r.m.raw.as_deref().unwrap_or(""))) {
        flags.set("embedded_date_in_number");
    }
    if acts.len() > 1 {
        flags.set("cites_other_acts");
    }
    if primary.references.is_empty() {
        flags.set("no_number");
    }
    let any_date = primary.date.m.status != Status::Absent
        || primary.references.iter().any(|r| r.date.is_some());
    if !any_date {
        flags.set("no_date");
    }
    if all_refs().any(|r| r.m.status == Status::OcrSuspected) {
        flags.set("malformed_reference");
        flags.set("ocr_noise");
    }
    if acts.iter().any(|a| a.date.m.status == Status::OcrSuspected) {
        flags.set("ocr_noise");
    }
    if t.find_folded(0, "en sigle").is_some() {
        flags.set("sigle_clause");
    }
    let trimmed = t.trim_end(0, t.len());
    if t.slice(0, trimmed).ends_with("...") || t.slice(0, trimmed).ends_with('…') {
        flags.set("truncated_title");
    }
    for (needle, f) in [
        ("version consolidee", "consolidated_mention"),
        ("texte consolide", "consolidated_mention"),
        ("coordonne", "consolidated_mention"),
        ("republication", "republication_mention"),
        ("rectificatif", "corrigendum_mention"),
        ("erratum", "corrigendum_mention"),
        ("corrigendum", "corrigendum_mention"),
    ] {
        if t.find_folded(0, needle).is_some() {
            flags.set(f);
        }
    }
    if no_type && primary.references.is_empty() {
        flags.set("unparseable");
        flags.set("needs_adjudication");
    }
    if primary.date.m.status == Status::Ambiguous {
        flags.set("needs_adjudication");
    }
}
