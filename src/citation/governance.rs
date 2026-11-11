//! Which relation phrase speaks about which cited act.

use crate::citation::relation_phrases;

use crate::citation::phrases::partial_of;
use crate::citation::scope::{
    attached_scope, clause_breaks, clause_start, restricted, scope_before,
};
use crate::citation::{Citation, CitationRole, CitedRelation, Direction, RelationPhrase};
use crate::text::{tokens, Text};

/// Whether `[s, e)` holds only light punctuation and « tel(le)(s) que ». A clause
/// break in it (`;`, a line break) means the phrase opens a new clause, so it
/// does not describe the act before it: « Vu la loi A ;⏎Vu le décret B ».
fn describes_previous(t: &Text, s: usize, e: usize) -> bool {
    if clause_breaks(t, s, e) {
        return false;
    }
    let gap = t.folded(s, e);
    let words: Vec<&str> = gap
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    // « …, telle que modifiée par »: the phrase describes a text named before it,
    // however long that text's own subject clause runs.
    let qualifies = matches!(
        words.as_slice(),
        [.., "tel" | "telle" | "tels" | "telles", "que"]
    );
    qualifies || matches!(words.as_slice(), [] | ["ainsi"])
}

/// Whether « tel(le)(s) que » comes right before `pos`.
fn after_tel_que(t: &Text, pos: usize) -> bool {
    let toks = tokens(t, pos.saturating_sub(24), pos);
    matches!(
        toks.iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice(),
        [.., "tel" | "telle" | "tels" | "telles", "que"]
    )
}

fn effect(t: &Text, p: &RelationPhrase, act_start: usize) -> CitedRelation {
    let partial = restricted(t, p)
        || match p.direction {
            Direction::Outgoing => attached_scope(t, act_start),
            Direction::Incoming => scope_before(t, p.span.0),
        };
    let relation_type = if partial {
        partial_of(p.relation_type).unwrap_or(p.relation_type)
    } else {
        p.relation_type
    };
    CitedRelation {
        relation_type,
        direction: p.direction,
        phrase: p.raw.clone(),
        phrase_span: p.span,
    }
}

/// The relation phrase that governs the citation at `idx`, if any.
fn governing(
    t: &Text,
    phrases: &[RelationPhrase],
    cites: &[Citation],
    idx: usize,
) -> Option<CitedRelation> {
    let c = &cites[idx];
    let named_before = |p: &RelationPhrase, cited_only: bool| {
        cites.iter().take(idx).any(|o| {
            (!cited_only || o.role == CitationRole::Cited)
                && o.span.1 <= p.span.0
                && !clause_breaks(t, o.span.1, p.span.0)
        })
    };
    // The nearest phrase before the citation, in the same clause. A phrase
    // after « tel que » with no act named before it (« Vu tel que modifié … le
    // décret … ») says what happened to the act, so the phrase before it governs.
    let p = phrases
        .iter()
        .rev()
        .filter(|p| p.span.1 <= c.span.0 && !clause_breaks(t, p.span.1, c.span.0))
        .find(|p| !(after_tel_que(t, p.span.0) && !named_before(p, false)))?;
    // A passive phrase after a named act acts on that act, not on what follows.
    if p.passive && named_before(p, true) {
        return None;
    }
    // Another phrase or a cited act between them ends its reach,
    // except acts listed after the same phrase (« abroge la loi X et le décret Y »).
    let listed = cites
        .iter()
        .take(idx)
        .filter(|o| o.span.0 >= p.span.1 && o.role == CitationRole::Cited)
        .all(|o| !clause_breaks(t, o.span.1, c.span.0));
    if !listed {
        return None;
    }
    // A phrase right after a cited act describes that act (« X, modifié par Y »).
    let prev_named = cites.iter().take(idx).rfind(|o| o.span.1 <= p.span.0);
    if let Some(prev) = prev_named {
        let about_previous = describes_previous(t, prev.span.1, p.span.0);
        if about_previous && prev.role == CitationRole::Cited {
            return None;
        }
        // A participle after a named act, other than this text, describes that act.
        if p.participial && prev.role == CitationRole::Cited {
            return None;
        }
    }
    Some(effect(t, p, c.span.0))
}

/// Acts a passive phrase acts on: those named before it in its clause, with no
/// other phrase before them (« L'Ordonnance n° … ainsi que toutes les
/// dispositions contraires sont abrogées »).
fn passive_targets(t: &Text, phrases: &[RelationPhrase], cites: &mut [Citation]) {
    for p in phrases.iter().filter(|p| p.passive) {
        let start = clause_start(t, p.span.0);
        for c in cites.iter_mut() {
            let before = c.span.0 >= start && c.span.1 <= p.span.0;
            let free = !phrases
                .iter()
                .any(|o| o.span.0 >= start && o.span.1 <= c.span.0);
            if c.role == CitationRole::Cited && c.relation.is_none() && before && free {
                c.relation = Some(effect(t, p, c.span.0));
            }
        }
    }
}

/// Give each cited act the relation the text states to it: the phrase that
/// governs it, or a passive phrase after it.
pub(crate) fn attach_relations(t: &Text, cites: &mut [Citation]) {
    let phrases = relation_phrases(t);
    for i in 0..cites.len() {
        if cites[i].role == CitationRole::Cited {
            cites[i].relation = governing(t, &phrases, cites, i);
        }
    }
    passive_targets(t, &phrases, cites);
}
