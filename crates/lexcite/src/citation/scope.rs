//! Whether an effect is partial: a scope attached to the cited act, or a unit of this text before an incoming phrase.

use crate::citation::RelationPhrase;
use crate::lexicon::is_scope_adverb;
use crate::lexicon::vocabulary::active;
use crate::text::{tokens, Text};

/// A clause ends at `;`, a line break, or a sentence stop before a capital.
pub(crate) fn clause_breaks(t: &Text, s: usize, e: usize) -> bool {
    (s..e).any(|i| {
        let c = t.chars[i];
        c == ';'
            || c == '\n'
            || (c == '.'
                && t.at(i + 1) == Some(' ')
                && t.at(i + 2).is_some_and(char::is_uppercase)
                && !t.at(i.wrapping_sub(1)).is_some_and(|p| p.is_ascii_digit()))
    })
}

/// Where the clause holding `pos` starts.
pub(crate) fn clause_start(t: &Text, pos: usize) -> usize {
    (0..pos)
        .rev()
        .find(|&i| clause_breaks(t, i, i + 1))
        .map_or(0, |i| i + 1)
}

/// Where the part of this text an incoming phrase speaks of starts. Any
/// sentence stop ends it (« … de la présente ordonnance. ( - Modifié par … »),
/// except a stop after a number (« Article 13. - Modifié par … »).
fn unit_start(t: &Text, pos: usize) -> usize {
    (0..pos)
        .rev()
        .find(|&i| {
            let c = t.chars[i];
            c == ';'
                || c == '\n'
                || (c == '.'
                    && t.at(i + 1) == Some(' ')
                    && !t.at(i.wrapping_sub(1)).is_some_and(|p| p.is_ascii_digit()))
        })
        .map_or(0, |i| i + 1)
}

/// A noun that names a part of a text. The adverbs of the list modify a phrase instead.
fn is_scope_word(w: &str) -> bool {
    !is_scope_adverb(w) && active().words.scope.iter().any(|entry| entry == w)
}

/// Whether a restricting adverb sits inside the phrase (« abrogé partiellement
/// par »). After the phrase, « abroge uniquement le décret … » names which act,
/// not which part, and « notamment » (« in particular ») lists examples.
pub(crate) fn restricted(t: &Text, p: &RelationPhrase) -> bool {
    tokens(t, p.span.0, p.span.1)
        .iter()
        .any(|w| is_scope_adverb(w) && w != "notamment")
}

/// A scope attached to the cited act starting at `act_start`: « les articles 3
/// et 4 du Décret », « certaines dispositions de l'ordonnance-loi », « le titre
/// VI de la Loi ». A scope further away (« toutes les dispositions contraires…,
/// notamment le Décret ») does not narrow the act.
pub(crate) fn attached_scope(t: &Text, act_start: usize) -> bool {
    let toks = tokens(t, act_start.saturating_sub(200), act_start);
    let back: Vec<&str> = toks.iter().rev().map(String::as_str).collect();
    let mut i = 0;
    while back
        .get(i)
        .is_some_and(|w| matches!(*w, "de" | "du" | "des" | "d" | "la" | "le" | "l" | "les"))
    {
        i += 1;
    }
    // The numbers of the scope (`3 et 4`, `60 à 62`, `VI`, `1er`). A connector
    // counts only inside such a list, so « … approuvé à l'ordonnance » is no scope.
    let number = |w: &str| {
        w.starts_with(|c: char| c.is_ascii_digit())
            || (w.len() <= 5 && w.chars().all(|c| "ivxlc".contains(c)))
            || matches!(w, "premier" | "bis" | "ter")
    };
    // « l'annexe I à l'arrêté », « le règlement annexé à l'ordonnance »: the annex of the act.
    if back
        .get(i)
        .is_some_and(|w| matches!(*w, "a" | "au" | "aux"))
    {
        let mut k = i + 1;
        while back.get(k).is_some_and(|w| number(w)) {
            k += 1;
        }
        if back
            .get(k)
            .is_some_and(|w| matches!(*w, "annexe" | "annexes"))
        {
            return true;
        }
    }
    let connector = |w: &str| matches!(w, "," | "et" | "a" | "au" | "aux" | "alinea" | "alineas");
    let mut seen_number = false;
    while let Some(w) = back.get(i).copied() {
        if is_scope_word(w) {
            break;
        }
        if number(w) {
            seen_number = true;
        } else if !(seen_number && connector(w)) {
            break;
        }
        i += 1;
    }
    back.get(i).is_some_and(|w| is_scope_word(w))
}

/// A scope of this text before an incoming phrase (« Article 13. - Modifié par »).
pub(crate) fn scope_before(t: &Text, phrase_start: usize) -> bool {
    tokens(t, unit_start(t, phrase_start), phrase_start)
        .iter()
        .any(|w| is_scope_word(w))
}
