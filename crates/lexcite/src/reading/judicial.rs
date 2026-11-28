//! Judicial titles: the decision, the case number and the parties. The
//! Jurisdiction that opens a title is read by `reading::jurisdiction`.
//!
//! A judicial title does not follow the normative shape. It may open with its
//! Jurisdiction (`CCJA : …`), name the parties before the decision
//! (`X C/ Y -Arrêt n° 168/2023 du 13 juillet 2023`), or name only a roll
//! (`Cour constitutionnelle : R.const. 2245`). The platform rewrites legacy
//! titles, dropping a held Jurisdiction into the Work metadata and spelling out
//! the roll (`Arrêt Rôle Constitutionnel 1699 du 15 mars 2022`), so a
//! Jurisdiction may also arrive as a hint beside the title.

use crate::reading::document_type::{match_type, TypeContext};
use crate::record::{DocumentTypeMention, Mention, Party, PartyRole, Span};
use crate::text::Text;

/// The decision type that follows the parties: a judicial document type after a
/// separator (`-ARRET`, `, Arrêt`, `– Jugement`), or written in capitals.
pub fn decision_after_parties(t: &Text, from: usize) -> Option<DocumentTypeMention> {
    let mut i = from;
    while i < t.len() {
        if t.word_end(i).is_some() {
            if let Some(dt) = match_type(t, i, TypeContext::Judicial) {
                let before = (from..i).rev().find(|&j| !t.chars[j].is_whitespace());
                let after_sep = before.is_none_or(|j| {
                    matches!(
                        t.chars[j],
                        '-' | '–' | '—' | ',' | ':' | '(' | '"' | '«' | ';'
                    )
                });
                let e = dt.m.end().unwrap_or(i);
                let capitals = t.chars[i..e].iter().all(|c| !c.is_lowercase());
                // `X C/ Y Arrêt N° 332/2020`: a capitalised ruling or judgment, with no dash.
                let named =
                    t.chars[i].is_uppercase() && matches!(dt.value, Some("arret" | "jugement"));
                // Followed by its number, its date or a roll. « du » must open a date:
                // in « Requête du président … » it does not.
                let numbered = {
                    let q = t.skip_ws(e);
                    crate::reading::reference::prefix_at(t, q).is_some()
                        || crate::reading::date::parse_dated_by(t, q).is_some()
                        || crate::reading::reference::case_number_at(t, q).is_some()
                };
                if (after_sep || capitals || named) && numbered {
                    return Some(dt);
                }
            }
        }
        i += 1;
    }
    None
}

/// `X C/ Y`, `X contre Y`, `X c. Y` inside `[s, e)`: the claimant and the respondent.
pub fn parties_in(t: &Text, s: usize, e: usize) -> Vec<Party> {
    let Some((ms, me)) = versus_marker(t, s, e) else {
        return Vec::new();
    };
    let mut cs = t.skip_ws_punct(s);
    if let Some(w) = t.word_is(cs, "affaire") {
        cs = t.skip_ws_punct(w);
    }
    let ce = t.trim_end_punct(cs, ms);
    let rs = t.skip_ws(me);
    let re = t.trim_end_punct(rs, e);
    if ce <= cs || re <= rs {
        return Vec::new();
    }
    vec![
        Party {
            m: Mention::clear(t, cs, ce),
            party_role: PartyRole::Claimant,
        },
        Party {
            m: Mention::clear(t, rs, re),
            party_role: PartyRole::Respondent,
        },
    ]
}

fn versus_marker(t: &Text, s: usize, e: usize) -> Option<Span> {
    let markers = &crate::lexicon::vocabulary::active().party_markers;
    (s..e).find_map(|i| {
        let boundary = i == 0 || !t.chars[i - 1].is_alphanumeric();
        if !boundary {
            return None;
        }
        markers
            .iter()
            .filter_map(|marker| {
                let end = i + marker.form.chars().count();
                (end <= e
                    && t.starts_with_folded(i, &marker.form)
                    && (!marker.followed_by_space || t.at(end) == Some(' '))
                    && (!marker.form.ends_with(char::is_alphanumeric)
                        || !t.at(end).is_some_and(char::is_alphanumeric)))
                .then_some(end)
            })
            .max()
            .map(|end| (i, end))
    })
}

/// The segment of `[s, e)` that names parties, split on ` - ` separators.
pub fn party_segment(t: &Text, s: usize, e: usize) -> Option<Span> {
    let mut start = s;
    let mut i = s;
    while i <= e {
        let at_sep = i == e
            || (matches!(t.chars[i], '-' | '–' | '—')
                && t.at(i.wrapping_sub(1)) == Some(' ')
                && t.at(i + 1).is_some_and(|c| c == ' ' || c.is_alphabetic()));
        if at_sep {
            if versus_marker(t, start, i).is_some() {
                return Some((start, i));
            }
            start = i + 1;
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decision_after_the_parties() {
        let t = Text::new(
            "KINDO MOUMOUNI C/ Jean Claude MIANET -Arrêt N° 292/2020 du 1er octobre 2020",
        );
        let dt = decision_after_parties(&t, 0).unwrap();
        assert_eq!(dt.value, Some("arret"));
        let ps = parties_in(&t, 0, dt.m.start().unwrap());
        assert_eq!(ps[0].m.raw.as_deref(), Some("KINDO MOUMOUNI"));
        assert_eq!(ps[1].m.raw.as_deref(), Some("Jean Claude MIANET"));
    }

    #[test]
    fn a_word_in_the_description_is_not_the_decision() {
        let t = Text::new("X c/ Y, suspension de la décision prise");
        assert!(decision_after_parties(&t, 0).is_none());
    }

    #[test]
    fn party_segment_after_the_description() {
        let s = "ROR 648 - suspension pour contrefaçon - Affaire Imexco Sarl c. RDC et Fu Zhen";
        let t = Text::new(s);
        let (a, b) = party_segment(&t, 8, t.len()).unwrap();
        let ps = parties_in(&t, a, b);
        assert_eq!(ps[0].m.raw.as_deref(), Some("Imexco Sarl"));
        assert_eq!(ps[1].m.raw.as_deref(), Some("RDC et Fu Zhen"));
    }
}
