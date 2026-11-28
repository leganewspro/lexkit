//! Operators (« modifiant », « portant abrogation de ») and the acts they name.

use super::document_type::{match_type, TypeContext};
use super::zone::{assemble, parse_zone, Zone};
use crate::lexicon::vocabulary::{active, relation_key};
use crate::record::{Act, ActIds, ReferenceKind, Relation, Role, Span, TypeMention};
use crate::text::{is_apostrophe, Text};

fn match_op(t: &Text, p: usize) -> Option<(Relation, usize)> {
    let p = t.skip_ws(p);
    let operators = &active().title_operators;
    let mut words = t.words(p);
    let first = words.next()?;
    let candidates = operators.iter().filter(|op| op.words[0] == first.folded);
    let longest = candidates.clone().map(|op| op.words.len()).max()?;
    let rest: Vec<_> = words.take(longest - 1).collect();
    candidates
        .filter_map(|o| {
            let words = rest.get(..o.words.len() - 1)?;
            let end = words.last().map_or(first.end, |word| word.end);
            words
                .iter()
                .zip(&o.words[1..])
                .all(|(actual, expected)| &actual.folded == expected)
                .then(|| {
                    (
                        Relation {
                            spec: o.spec.as_str(),
                            relation_type: relation_key(&o.relation_type)
                                .expect("validated title operator"),
                        },
                        end,
                    )
                })
        })
        .max_by_key(|(_, end)| *end)
}

/// An operator at `p` followed by a named act (« abrogeant le décret n° … »),
/// as opposed to one that opens a subject (« et portant création du comité »).
fn cites_act_at(t: &Text, p: usize) -> bool {
    parse_ops(t, p).is_some_and(|(_, _, after)| read_named_act(t, after).is_some())
}

/// Operator phrase at `p`: relations, span of the operator words, and where the cited act starts.
pub fn parse_ops(t: &Text, p: usize) -> Option<(Vec<Relation>, Span, usize)> {
    let start = t.skip_ws(p);
    let (o, mut last_end) = match_op(t, start)?;
    let mut rels = vec![o];
    // `modifiant et complétant`, `modifiant, complétant`
    loop {
        let q = t.skip_ws(last_end);
        let after_join = if t.at(q) == Some(',') {
            Some(q + 1)
        } else {
            t.word_is(q, "et")
        };
        let Some(e) = after_join else { break };
        let Some((o2, e2)) = match_op(t, e) else {
            break;
        };
        if !rels.iter().any(|r| r.spec == o2.spec) {
            rels.push(o2);
        }
        last_end = e2;
    }
    // Swallow `de`, `du`, `des`, `d'` after `portant modification` and similar.
    let mut after = last_end;
    for w in ["de", "du", "des", "d"] {
        if let Some(e) = t.word_is(after, w) {
            after = if t.at(e).is_some_and(is_apostrophe) {
                e + 1
            } else {
                e
            };
            break;
        }
    }
    Some((rels, (start, last_end), after))
}

pub fn skip_determiners(t: &Text, mut p: usize) -> usize {
    loop {
        let q = t.skip_ws(p);
        match active()
            .words
            .determiners
            .iter()
            .find_map(|d| t.word_is(q, d))
        {
            Some(e) => {
                p = if t.at(e).is_some_and(is_apostrophe) {
                    e + 1
                } else {
                    e
                }
            }
            None => return q,
        }
    }
}

/// An act named at `p` (after determiners): its type and zone, or nothing.
pub fn read_named_act(t: &Text, p: usize) -> Option<(Option<TypeMention>, Zone)> {
    let p = skip_determiners(t, p);
    let dt = match_type(t, p, TypeContext::Normative);
    let type_end = dt.as_ref().and_then(|d| d.m.end()).unwrap_or(p);
    let zone = parse_zone(t, type_end);
    // A plural document type with no number or date is a common noun (« portant
    // approbation des décisions de l'assemblée générale »), not an act; so is
    // a type whose word is a common noun (« du formulaire unique »).
    let common_noun = |d: &TypeMention| {
        d.reading.plural
            || d.reading
                .work_type
                .is_some_and(|w| active().words.common_noun_types.iter().any(|key| key == w))
    };
    let dt = dt.filter(|d| !(common_noun(d) && zone.refs.is_empty() && zone.dates.is_empty()));
    if dt.is_none() && zone.refs.is_empty() {
        return None;
    }
    Some((dt, zone))
}

/// Related acts after an operator. Returns the acts and where they end.
pub fn parse_related(
    t: &Text,
    rels: Vec<Relation>,
    op_span: Span,
    mut pos: usize,
    ids: &mut ActIds,
) -> (Vec<Act>, usize) {
    let mut acts = Vec::new();
    while let Some((dt, zone)) = read_named_act(t, pos) {
        pos = zone.end;
        let a = assemble(t, zone, ReferenceKind::Number, None);
        acts.push(Act {
            act_id: ids.allocate(),
            role: Role::Related,
            relations: rels.clone(),
            relation_span: Some(op_span),
            document_type: dt.unwrap_or_else(TypeMention::unknown),
            references: a.references,
            date: a.date,
        });
        // `… et la loi n° …` cites a second act with the same operation.
        match t.word_is(t.skip_ws_punct(pos), "et") {
            Some(e) if match_type(t, skip_determiners(t, e), TypeContext::Normative).is_some() => {
                pos = e;
            }
            _ => break,
        }
    }
    (acts, pos)
}

/// In a primary subject, an operator introduced by `et` or `,` (G8). Returns (cut, operator start).
pub fn embedded_operator(t: &Text, from: usize) -> Option<(usize, usize)> {
    let mut i = from;
    while i < t.len() {
        if t.chars[i] == ',' && cites_act_at(t, i + 1) {
            return Some((i, t.skip_ws(i + 1)));
        }
        if let Some(we) = t.word_end(i) {
            if t.folded(i, we) == "et" && cites_act_at(t, we) {
                return Some((i, t.skip_ws(we)));
            }
            i = we;
        } else {
            i += 1;
        }
    }
    None
}
