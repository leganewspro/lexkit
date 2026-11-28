//! What follows the head: an avenant's parent contract, a decision's
//! description, or an operator with the acts it names, and the subject.

use super::agreement;
use super::head::Head;
use crate::lexicon::vocabulary::active;
use crate::reading::operator::{embedded_operator, parse_ops, parse_related};
use crate::record::{
    Act, ActIds, AppliesTo, Mention, ReferenceKind, Scheme, Span, Status, SubjectClause,
};
use crate::text::Text;

/// The rest of a title once its head is read.
pub(crate) struct Tail {
    /// Related acts, in reading order.
    pub(crate) related: Vec<Act>,
    pub(crate) subject: Option<SubjectClause>,
    /// Where the identification of the primary act ends: the rest of the
    /// title is operators, cited acts and the subject.
    pub(crate) head_end: usize,
}

impl Tail {
    /// Read what follows the head. An avenant that names its parent contract
    /// turns the primary act's own number into a sequence number.
    pub(crate) fn read(t: &Text, head: &Head, primary: &mut Act, ids: &mut ActIds) -> Tail {
        let zone_end = head.zone.end;
        if primary.document_type.reading.value == Some("avenant") {
            avenant(t, zone_end, primary, ids)
        } else if head.judicial {
            Tail {
                related: Vec::new(),
                subject: judicial_description(t, zone_end, head),
                head_end: zone_end,
            }
        } else {
            normative(t, zone_end, ids)
        }
    }
}

/// An avenant names its parent contract, a related act it amends; its own
/// number is a sequence inside that contract.
fn avenant(t: &Text, zone_end: usize, primary: &mut Act, ids: &mut ActIds) -> Tail {
    let Some((parent, end)) = agreement::parent_contract(t, zone_end, ids) else {
        return Tail {
            related: Vec::new(),
            subject: None,
            head_end: zone_end,
        };
    };
    for r in primary.references.iter_mut() {
        r.kind = ReferenceKind::SequenceNumber;
        r.scheme = Scheme::Other;
    }
    Tail {
        related: vec![parent],
        subject: None,
        head_end: end,
    }
}

/// What follows a decision is its description; the parties were read with the head.
fn judicial_description(t: &Text, zone_end: usize, head: &Head) -> Option<SubjectClause> {
    let p = t.skip_ws_punct(zone_end);
    let party_spans: Vec<Span> = head.parties.iter().filter_map(|x| x.m.span).collect();
    let description_end = party_spans
        .iter()
        .filter(|(s, _)| *s >= p)
        .map(|(s, _)| *s)
        .min()
        .unwrap_or(t.len());
    // `… - Affaire X c. Y`: the description stops at the dash before the parties.
    let cut = (p..description_end)
        .rev()
        .find(|&j| matches!(t.chars[j], '-' | '–' | '—') && t.at(j.wrapping_sub(1)) == Some(' '))
        .filter(|_| description_end < t.len())
        .unwrap_or(description_end);
    let e = t.trim_end_punct(p, cut);
    (e > p)
        .then(|| subject_from(t, p, e, AppliesTo::Primary))
        .flatten()
}

/// An operator with the acts it names, then the subject of the last of them;
/// or a primary subject, cut where an operator names an act (G8).
fn normative(t: &Text, zone_end: usize, ids: &mut ActIds) -> Tail {
    let p = t.skip_ws_punct(zone_end);
    let mut related = Vec::new();
    let mut subject = None;
    // An operator names a relation only when an act follows it. Otherwise
    // (« portant création du comité… ») its first word opens the subject.
    let cited = parse_ops(t, p)
        .map(|(rels, span, after)| parse_related(t, rels, span, after, ids))
        .filter(|(acts, _)| !acts.is_empty());
    if let Some((acts, end)) = cited {
        related = acts;
        let q = t.skip_ws_punct(end);
        if let Some(ie) = intro_at(t, q) {
            subject = subject_from(t, t.skip_ws(ie), t.len(), AppliesTo::Related);
        }
    } else if let Some(ie) = intro_at(t, p) {
        let s = t.skip_ws(ie);
        match embedded_operator(t, s) {
            Some((cut, op)) => {
                subject = subject_from(t, s, cut, AppliesTo::Primary);
                if let Some((rels, span, after)) = parse_ops(t, op) {
                    related = parse_related(t, rels, span, after, ids).0;
                }
            }
            None => subject = subject_from(t, s, t.len(), AppliesTo::Primary),
        }
    } else if p < t.len() {
        subject = subject_from(t, p, t.len(), AppliesTo::Primary).map(|mut s| {
            s.m.status = Status::Ambiguous;
            s.m.note = Some("No introducer word; boundary uncertain.".into());
            s
        });
    }
    Tail {
        related,
        subject,
        head_end: zone_end,
    }
}

fn is_introducer_at(t: &Text, p: usize) -> Option<usize> {
    let w = t.words_from(p, 1).into_iter().next()?;
    (w.start == t.skip_ws(p) && active().words.introducers.contains(&w.folded)).then_some(w.end)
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

fn subject_from(t: &Text, s: usize, e: usize, applies_to: AppliesTo) -> Option<SubjectClause> {
    let e = t.trim_end(s, e);
    (e > s).then(|| SubjectClause {
        m: Mention::clear(t, s, e),
        applies_to,
    })
}
