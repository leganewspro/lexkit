//! The platform jurisdiction a court name designates (`Cour suprême de justice`,
//! `CSJ`, `Tribunal de commerce de Kinshasa-Gombe`).
//!
//! Names are compared word by word on the folded text, ignoring punctuation, so
//! `Kinshasa/Gombe`, `Kinshasa-Gombe` and `Kinshasa Gombe` are one name. The
//! longest name wins (`Cour militaire de Kinshasa/Gombe` over nothing shorter
//! matching). An abbreviation (`CSJ`, `C.C.J.A.`) counts only when the title
//! writes it in capitals, so `Ce décret` never reads as the Conseil d'État.

use crate::lexicon::{PlatformJurisdiction, PLATFORM_JURISDICTIONS};
use crate::text::{is_combining, Text};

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

/// The jurisdiction named at the start of `[s, e)`, and where its name ends.
pub fn resolve_jurisdiction(
    t: &Text,
    s: usize,
    e: usize,
) -> Option<(&'static PlatformJurisdiction, usize)> {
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
    by_name.or_else(|| abbreviation(&ws))
}

/// `CSJ`, `CCJA` or `C.S.J.`: capital letters, in one word or one letter per word.
fn abbreviation(ws: &[NameWord]) -> Option<(&'static PlatformJurisdiction, usize)> {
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
