//! Reading a Jurisdiction: the one that opens a judicial title (`CCJA : …`),
//! or the one the corpus files a Work under, and the platform Jurisdiction its
//! name designates (`Cour suprême de justice`, `CSJ`, `Tribunal de commerce de
//! Kinshasa-Gombe`).
//!
//! Names are compared word by word on the folded text, ignoring punctuation, so
//! `Kinshasa/Gombe`, `Kinshasa-Gombe` and `Kinshasa Gombe` are one name. The
//! longest name wins (`Cour militaire de Kinshasa/Gombe` over nothing shorter
//! matching). An abbreviation (`CSJ`, `C.C.J.A.`) counts only when the title
//! writes it in capitals, so `Ce décret` never reads as the Conseil d'État; an
//! alias from `jurisdiction.toml` (`lccja`) counts in any case.

use crate::lexicon::vocabulary::active;
use crate::lexicon::{Jurisdiction, PLATFORM_JURISDICTIONS};
use crate::record::{Mention, Status};
use crate::text::{is_combining, Text};

/// A Jurisdiction a title names, or the corpus names beside it.
#[derive(Debug, Clone)]
pub struct JurisdictionReading {
    pub mention: Mention,
    /// The platform Jurisdiction the name designates, when it designates one.
    pub jurisdiction: Option<&'static Jurisdiction>,
}

impl JurisdictionReading {
    /// The legal order of the decision (`jurisdiction.value` of the
    /// specification): the Jurisdiction's, or `CD` when the platform does not
    /// hold the Jurisdiction.
    pub fn legal_order(&self) -> &'static str {
        self.jurisdiction.map_or("CD", |j| j.legal_order())
    }
}

/// The Jurisdiction that opens a title, followed by `:` or a dash. Returns it
/// and where its separator ends. When the name designates a platform
/// Jurisdiction, the mention ends with that name (`TRIBUNAL DE GRANDE INSTANCE
/// DE KANANGA`, not the registry words after it).
pub fn jurisdiction_prefix(t: &Text, start: usize) -> Option<(JurisdictionReading, usize)> {
    let opening = active()
        .jurisdiction
        .openings
        .iter()
        .find(|o| t.starts_with_folded(start, o))?;
    let name_end = start + opening.chars().count();
    // The name may go on (`Cour d'appel de Kinshasa/Gombe`) up to its separator.
    let limit = (name_end + 80).min(t.len());
    let sep = (name_end..limit).find(|&i| matches!(t.chars[i], ':' | '-' | '–' | '—'))?;
    // A dash inside the name (`Kinshasa-Gombe`) is not a separator; require spacing or `:`.
    let spaced = t.chars[sep] == ':' || t.at(sep.saturating_sub(1)) == Some(' ');
    if !spaced {
        return None;
    }
    // A short opening must end a word (`CCJA :`, not `CCJAX`).
    if t.at(name_end).is_some_and(|c| c.is_alphanumeric()) {
        return None;
    }
    let resolved = resolve_jurisdiction(t, start, sep);
    let end = resolved.map_or_else(|| t.trim_end(start, sep), |(_, e)| e);
    let reading = JurisdictionReading {
        mention: Mention::clear(t, start, end),
        jurisdiction: resolved.map(|(j, _)| j),
    };
    Some((reading, t.skip_ws(sep + 1)))
}

/// The Jurisdiction named in the corpus metadata, when the title no longer says it.
pub fn jurisdiction_from_hint(name: &str) -> Option<JurisdictionReading> {
    let t = Text::new(name.trim());
    active()
        .jurisdiction
        .openings
        .iter()
        .find(|o| t.starts_with_folded(0, o))?;
    let mention = Mention {
        span: None,
        raw: Some(name.trim().to_string()),
        status: Status::Inferred,
        note: Some("Court from the corpus metadata; the title does not name it.".into()),
    };
    Some(JurisdictionReading {
        mention,
        jurisdiction: resolve_jurisdiction(&t, 0, t.len()).map(|(j, _)| j),
    })
}

/// A word of `[s, e)`: its folded letters and digits, and where it ends.
struct NameWord {
    folded: String,
    raw_upper: bool,
    end: usize,
}

fn name_words(t: &Text, s: usize, e: usize) -> Vec<NameWord> {
    let mut out: Vec<NameWord> = Vec::new();
    let mut i = s;
    while i < e {
        if !t.chars[i].is_alphanumeric() {
            i += 1;
            continue;
        }
        let start = i;
        let mut folded = String::new();
        while i < e && (t.chars[i].is_alphanumeric() || is_combining(t.chars[i])) {
            if !is_combining(t.fold[i]) {
                folded.push(t.fold[i]);
            }
            i += 1;
        }
        let raw_upper = t.chars[start..i].iter().all(|c| !c.is_lowercase());
        out.push(NameWord {
            folded,
            raw_upper,
            end: i,
        });
    }
    out
}

/// The platform Jurisdiction named at the start of `[s, e)`, and where its name ends.
pub fn resolve_jurisdiction(
    t: &Text,
    s: usize,
    e: usize,
) -> Option<(&'static Jurisdiction, usize)> {
    let mut ws = name_words(t, s, e);
    // « La Cour suprême de justice », « Le Tribunal de paix … ».
    while ws
        .first()
        .is_some_and(|w| matches!(w.folded.as_str(), "la" | "le" | "l"))
    {
        ws.remove(0);
    }
    let by_name = PLATFORM_JURISDICTIONS
        .iter()
        .filter(|j| {
            ws.len() >= j.words.len() && ws.iter().zip(j.words).all(|(w, n)| w.folded == *n)
        })
        .max_by_key(|j| j.words.len())
        .map(|j| (j, ws[j.words.len() - 1].end));
    by_name.or_else(|| alias(&ws)).or_else(|| abbreviation(&ws))
}

/// `lccja`, « La Cour suprême »: another way of writing a held Jurisdiction.
fn alias(ws: &[NameWord]) -> Option<(&'static Jurisdiction, usize)> {
    active()
        .jurisdiction
        .aliases
        .iter()
        .filter(|(words, _)| {
            ws.len() >= words.len() && ws.iter().zip(words).all(|(w, n)| &w.folded == n)
        })
        .max_by_key(|(words, _)| words.len())
        .and_then(|(words, key)| Jurisdiction::by_key(key).map(|j| (j, ws[words.len() - 1].end)))
}

/// `CSJ`, `CCJA` or `C.S.J.`: capital letters, in one word or one letter per word.
fn abbreviation(ws: &[NameWord]) -> Option<(&'static Jurisdiction, usize)> {
    let first = ws.first().filter(|w| w.raw_upper)?;
    let mut candidates = vec![(first.folded.clone(), first.end)];
    if first.folded.len() == 1 {
        let mut letters = first.folded.clone();
        for w in ws[1..]
            .iter()
            .take_while(|w| w.raw_upper && w.folded.len() == 1)
        {
            letters.push_str(&w.folded);
            candidates.push((letters.clone(), w.end));
        }
    }
    candidates.into_iter().rev().find_map(|(letters, end)| {
        PLATFORM_JURISDICTIONS
            .iter()
            .find(|j| j.abbreviation == Some(letters.as_str()))
            .map(|j| (j, end))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jurisdiction_prefixes() {
        let t = Text::new("CCJA : Société X c/ Société Y");
        let (reading, rest) = jurisdiction_prefix(&t, 0).unwrap();
        let (c, m) = (reading.legal_order(), reading.mention);
        assert_eq!(c, "OHADA");
        assert_eq!(m.raw.as_deref(), Some("CCJA"));
        assert_eq!(rest, 7);
        let t = Text::new("Conseil d’État : ROR.1505 - Monsieur");
        assert_eq!(
            jurisdiction_prefix(&t, 0).unwrap().0.mention.raw.as_deref(),
            Some("Conseil d’État")
        );
        assert!(jurisdiction_prefix(&Text::new("Tribunalesque"), 0).is_none());
    }

    fn key(s: &str) -> Option<(&'static str, String)> {
        let t = Text::new(s);
        resolve_jurisdiction(&t, 0, t.len()).map(|(j, e)| (j.key, t.slice(0, e)))
    }

    #[test]
    fn names_resolve_whatever_their_punctuation() {
        assert_eq!(
            key("Tribunal de commerce de Kinshasa-Gombe").map(|k| k.0),
            Some("tribunal-de-commerce-de-kinshasa-gombe")
        );
        assert_eq!(
            key("Cour Commune de Justice et d’Arbitrage").map(|k| k.0),
            Some("cour-commune-de-justice-et-d-arbitrage")
        );
        assert_eq!(
            key("La Cour Suprême de Justice").map(|k| k.0),
            Some("cour-supreme-de-justice")
        );
    }

    #[test]
    fn the_name_ends_where_the_jurisdiction_does() {
        assert_eq!(
            key("TRIBUNAL DE GRANDE INSTANCE DE KANANGA GREFFE CIVIL Ville de Kananga"),
            Some((
                "tribunal-de-grande-instance-de-kananga",
                "TRIBUNAL DE GRANDE INSTANCE DE KANANGA".into()
            ))
        );
    }

    #[test]
    fn abbreviations_count_only_in_capitals() {
        assert_eq!(key("CSJ").map(|k| k.0), Some("cour-supreme-de-justice"));
        assert_eq!(
            key("C.C.J.A.").map(|k| k.0),
            Some("cour-commune-de-justice-et-d-arbitrage")
        );
        assert_eq!(
            key("CCJA").map(|k| k.0),
            Some("cour-commune-de-justice-et-d-arbitrage")
        );
        assert_eq!(key("Ce décret"), None);
        assert_eq!(key("Cour d'appel du Kongo-Central"), None);
    }
}
