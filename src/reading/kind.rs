//! The kind of an act named at a position: « Arrêté ministériel », « les Lois », « A.M. ».

use crate::lexicon::{
    DocumentKind, Family, ABBREVIATED_KINDS, BARE_ORDER, JUDICIAL_KINDS, NORMATIVE_KINDS,
};
use crate::record::{DocType, Mention, Status};
use crate::text::{Text, Word};

/// Which list of kinds applies: in a judicial title `Ordonnance` is an order of a court.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindContext {
    Normative,
    Judicial,
}

fn doc_type(t: &Text, s: usize, e: usize, k: &DocumentKind) -> DocType {
    DocType {
        m: Mention::clear(t, s, e),
        value: Some(k.spec),
        work_type: Some(k.work_type),
        family: k.family,
        plural: !k.words.is_empty() && t.match_phrase(s, k.words) != Some(e),
    }
}

/// The words of a kind at `p`, singular or plural: « les Arrêtés
/// interministériels n° … » names one joint act like « l'Arrêté interministériel ».
fn match_kind_words(ws: &[Word], words: &[&str]) -> Option<usize> {
    let fits = |w: &str, k: &str| w == k || (k.len() > 2 && w.strip_suffix('s') == Some(k));
    (ws.len() >= words.len() && ws.iter().zip(words).all(|(w, k)| fits(&w.folded, k)))
        .then(|| ws[words.len() - 1].end)
}

/// The kind of act named at `p`, if any.
/// The longest kind of the lexicon, in words (`loi de financement de la securite sociale`).
const MAX_KIND_WORDS: usize = 7;

pub fn match_type(t: &Text, p: usize, ctx: KindContext) -> Option<DocType> {
    let p = t.skip_ws(p);
    if p > 0 && t.chars[p - 1].is_alphanumeric() {
        return None;
    }
    // A judicial title reads its own list and the judicial kinds of the
    // normative list (`Arrêt de la Cour constitutionnelle`); on the same
    // words, its own list wins.
    let candidates: Box<dyn Iterator<Item = (&DocumentKind, bool)>> = match ctx {
        KindContext::Normative => Box::new(NORMATIVE_KINDS.iter().map(|k| (k, false))),
        KindContext::Judicial => Box::new(
            JUDICIAL_KINDS.iter().map(|k| (k, true)).chain(
                NORMATIVE_KINDS
                    .iter()
                    .filter(|k| k.family == Family::Judicial)
                    .map(|k| (k, false)),
            ),
        ),
    };
    // The words at `p` are read once, as many as the longest kind has.
    let ws = t.words_from(p, MAX_KIND_WORDS);
    // The longest phrase wins: `loi de finances rectificative` over `loi de finances`.
    let longest = candidates
        .filter(|(k, _)| !ws.is_empty() && !k.words.is_empty())
        .filter_map(|(k, own)| match_kind_words(&ws, k.words).map(|e| (e, own, k)))
        .max_by_key(|(e, own, _)| (*e, *own))
        .map(|(e, _, k)| (e, k));
    if let Some((e, k)) = longest {
        return Some(doc_type(t, p, e, k));
    }
    if ctx == KindContext::Normative {
        for (abbr, k) in ABBREVIATED_KINDS {
            let n = abbr.chars().count();
            if t.starts_with_folded(p, abbr) && !t.at(p + n).is_some_and(|c| c.is_alphabetic()) {
                return Some(doc_type(t, p, p + n, k));
            }
        }
        let e = t.word_is(p, "arrete")?;
        let mut dt = doc_type(t, p, e, &BARE_ORDER);
        dt.m.status = Status::Ambiguous;
        dt.m.note = Some("Arrêté without ministériel, interministériel or provincial.".into());
        return Some(dt);
    }
    None
}

/// Whether the act named at `p` is what another act is attached to: it follows
/// « à la », « à l' », « au » or « aux » (« Protocole à la Charte », « Avenant au
/// contrat »). The date after such a name dates the enclosing act.
pub fn attached_at(t: &Text, p: usize) -> bool {
    let words: Vec<String> = t.fold[p.saturating_sub(12)..p]
        .iter()
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    matches!(
        words
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice(),
        [.., "a", "la" | "l"] | [.., "au" | "aux"]
    )
}
