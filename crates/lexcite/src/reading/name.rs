//! The name of an act and the date written after it (« la Convention de Vienne …, adoptée du 18 avril 1961 »).

use super::date::{parse_date, parse_dated_by};
use super::document_type::{attached_at, match_type, TypeContext};
use super::reference::prefix_at;
use crate::lexicon::vocabulary::active;
use crate::record::DateMention;
use crate::text::{is_apostrophe, Text};

/// A date written after the name of an act (« la Convention du caissier de
/// l'État du 20 janvier 2004 », « la Constitution de la République
/// démocratique du Congo du 18 février 2006 »). The name runs at most
/// twenty-four words from `from`. It may hold an acronym in brackets
/// (« (OHADA) »), a comma before its date (« …, du 13 février 1946 ») and a
/// participle of making (« signé à Port-Louis le 17 octobre 1993 »), after
/// which « le » also introduces the date. It stops at other punctuation, a
/// subject introducer, « tel que », another act or a number.
pub fn date_after_name(t: &Text, from: usize) -> Option<(DateMention, usize)> {
    let mut p = from;
    let mut made = false;
    // Through an attached act (« Protocole additionnel aux Conventions de Genève
    // du 12 août 1949 relatif … du 8 juin 1977 »), the first date may be that
    // act's own: it is kept only when no later date dates the enclosing act.
    let mut through_attached = false;
    let mut held: Option<(DateMention, usize)> = None;
    let word_at = |q: usize| t.word_end(q).map(|we| (we, t.folded(q, we)));
    for _ in 0..24 {
        let mut q = t.skip_ws(p);
        let Some(c) = t.at(q) else { break };
        if c == '(' {
            // An acronym in brackets belongs to the name.
            let Some(close) = (q + 1..(q + 40).min(t.len())).find(|&i| t.chars[i] == ')') else {
                break;
            };
            if t.chars[q + 1..close].contains(&'(') {
                break;
            }
            p = close + 1;
            continue;
        }
        if c == ',' {
            // A comma ends the name unless its date or a participle of making follows.
            let r = t.skip_ws(q + 1);
            let next = word_at(r).map(|(_, w)| w);
            let dated = parse_dated_by(t, r).is_some();
            if !dated
                && !next
                    .as_deref()
                    .is_some_and(|w| active().words.making.iter().any(|word| word == w))
            {
                break;
            }
            q = r;
        } else if matches!(c, ';' | ':' | ')' | '«' | '»' | '.' | '-' | '–' | '—') {
            break;
        }
        let Some((we, w)) = word_at(q) else { break };
        let found = parse_dated_by(t, q).or_else(|| {
            (made && w == "le")
                .then(|| parse_date(t, t.skip_ws(we)))
                .flatten()
        });
        if let Some((d, end)) = found {
            if through_attached && held.is_none() {
                held = Some((d, end));
                p = end;
                continue;
            }
            return Some((d, end));
        }
        if active().words.making.contains(&w) {
            made = true;
        } else if let Some(inner) = match_type(t, q, TypeContext::Normative) {
            // « Protocole à la Charte africaine … du 11 juillet 2003 »: the act the
            // instrument is attached to is part of its name. Any other act ends it.
            if !attached_at(t, q) {
                break;
            }
            through_attached = true;
            p = inner.m.end().unwrap_or(we);
            continue;
        } else if (active().words.introducers.contains(&w)
            && !active().words.name_describers.contains(&w))
            || active().words.name_stops.contains(&w)
            || prefix_at(t, q).is_some()
        {
            break;
        }
        p = if t.at(we).is_some_and(is_apostrophe) {
            we + 1
        } else {
            we
        };
    }
    held
}
