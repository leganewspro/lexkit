//! Judicial titles: the court, the decision, the case number and the parties.
//!
//! A judicial title does not follow the normative shape. It may open with the
//! court (`CCJA : …`), name the parties before the decision
//! (`X C/ Y -Arrêt n° 168/2023 du 13 juillet 2023`), or name only a roll
//! (`Cour constitutionnelle : R.const. 2245`). The platform rewrites legacy
//! titles, dropping a held court into the Work metadata and spelling out the
//! roll (`Arrêt Rôle Constitutionnel 1699 du 15 mars 2022`), so a court may
//! also arrive as a hint beside the title.

use super::jurisdiction::resolve_jurisdiction;
use crate::lexicon::{Court, PlatformJurisdiction, COURTS};
use crate::reading::kind::{match_type, KindContext};
use crate::record::{DocType, Mention, Party, PartyRole, Span, Status};
use crate::text::Text;

/// A court a title names, or the corpus names beside it.
#[derive(Debug, Clone)]
pub struct CourtReading {
    /// The court family that gives the jurisdiction code (`OHADA` for the CCJA).
    pub court: &'static Court,
    pub mention: Mention,
    /// The platform jurisdiction the name designates, when it designates one.
    pub jurisdiction: Option<&'static PlatformJurisdiction>,
}

/// The court that opens a title, followed by `:` or a dash. Returns the court and
/// where its separator ends. When the name designates a platform jurisdiction, the
/// mention ends with that name (`TRIBUNAL DE GRANDE INSTANCE DE KANANGA`, not the
/// registry words after it).
pub fn court_prefix(t: &Text, start: usize) -> Option<(CourtReading, usize)> {
    let court = COURTS
        .iter()
        .find(|c| t.starts_with_folded(start, c.name))?;
    let name_end = start + court.name.chars().count();
    // The name may go on (`Cour d'appel de Kinshasa/Gombe`) up to its separator.
    let limit = (name_end + 80).min(t.len());
    let sep = (name_end..limit).find(|&i| matches!(t.chars[i], ':' | '-' | '–' | '—'))?;
    // A dash inside the name (`Kinshasa-Gombe`) is not a separator; require spacing or `:`.
    let spaced = t.chars[sep] == ':' || t.at(sep.saturating_sub(1)) == Some(' ');
    if !spaced {
        return None;
    }
    // The prefix of a short court name must end the name (`CCJA :`, not `CCJAX`).
    if t.at(name_end).is_some_and(|c| c.is_alphanumeric()) {
        return None;
    }
    let resolved = resolve_jurisdiction(t, start, sep);
    let end = resolved.map_or_else(|| t.trim_end(start, sep), |(_, e)| e);
    let reading = CourtReading {
        court,
        mention: Mention::clear(t, start, end),
        jurisdiction: resolved.map(|(j, _)| j),
    };
    Some((reading, t.skip_ws(sep + 1)))
}

/// The court named in the corpus metadata, when the title no longer says it.
pub fn court_from_hint(name: &str) -> Option<CourtReading> {
    let t = Text::new(name.trim());
    let court = COURTS.iter().find(|c| t.starts_with_folded(0, c.name))?;
    let mention = Mention {
        span: None,
        raw: Some(name.trim().to_string()),
        status: Status::Inferred,
        note: Some("Court from the corpus metadata; the title does not name it.".into()),
    };
    Some(CourtReading {
        court,
        mention,
        jurisdiction: resolve_jurisdiction(&t, 0, t.len()).map(|(j, _)| j),
    })
}

/// The decision kind that follows the parties: a judicial kind word after a
/// separator (`-ARRET`, `, Arrêt`, `– Jugement`), or written in capitals.
pub fn decision_after_parties(t: &Text, from: usize) -> Option<DocType> {
    let mut i = from;
    while i < t.len() {
        if t.word_end(i).is_some() {
            if let Some(dt) = match_type(t, i, KindContext::Judicial) {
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
    let mut i = s;
    while i < e {
        let c = t.fold[i];
        let boundary = i == 0 || !t.chars[i - 1].is_alphanumeric();
        if boundary && c == 'c' {
            if t.at(i + 1) == Some('/') {
                return Some((i, i + 2));
            }
            if t.at(i + 1) == Some('.') && t.at(i + 2) == Some(' ') {
                return Some((i, i + 2));
            }
            if let Some(we) = t.word_is(i, "contre") {
                return Some((i, we));
            }
        }
        i += 1;
    }
    None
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
    fn court_prefixes() {
        let t = Text::new("CCJA : Société X c/ Société Y");
        let (reading, rest) = court_prefix(&t, 0).unwrap();
        let (c, m) = (reading.court, reading.mention);
        assert_eq!(c.jurisdiction, "OHADA");
        assert_eq!(m.raw.as_deref(), Some("CCJA"));
        assert_eq!(rest, 7);
        let t = Text::new("Conseil d’État : ROR.1505 - Monsieur");
        assert_eq!(
            court_prefix(&t, 0).unwrap().0.mention.raw.as_deref(),
            Some("Conseil d’État")
        );
        assert!(court_prefix(&Text::new("Tribunalesque"), 0).is_none());
    }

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
