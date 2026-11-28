//! The document type of an act named at a position: « Arrêté ministériel », « les Lois », « A.M. ».

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::lexicon::{
    IdentityFamily, TypePattern, ABBREVIATED_TYPES, BARE_ORDER, COMPOUND_TYPES, JUDICIAL_TYPES,
    NORMATIVE_TYPES,
};
use crate::record::{Mention, Status, TypeAnnotation, TypeMention};
use crate::text::{Text, Word};

/// Which list of document types applies: in a judicial title `Ordonnance` is an order of a court.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeContext {
    Normative,
    Judicial,
}

fn doc_type(t: &Text, s: usize, e: usize, k: &TypePattern) -> TypeMention {
    TypeMention {
        m: Mention::clear(t, s, e),
        reading: TypeAnnotation {
            value: Some(k.spec),
            work_type: Some(k.work_type),
            family: k.family,
            plural: !k.words.is_empty() && t.match_phrase(s, k.words) != Some(e),
        },
    }
}

/// The words of a document type at `p`, singular or plural: « les Arrêtés
/// interministériels n° … » names one joint act like « l'Arrêté interministériel ».
fn match_type_words(ws: &[Word], words: &[&str]) -> Option<usize> {
    let fits = |w: &str, k: &str| w == k || (k.len() > 2 && w.strip_suffix('s') == Some(k));
    (ws.len() >= words.len() && ws.iter().zip(words).all(|(w, k)| fits(&w.folded, k)))
        .then(|| ws[words.len() - 1].end)
}

fn hyphenated_type(t: &Text, first: &Word) -> Option<(usize, &'static TypePattern)> {
    let mut candidates = COMPOUND_TYPES
        .iter()
        .filter(|kind| kind.words[0] == first.folded)
        .peekable();
    candidates.peek()?;
    let skip_inline_space = |mut i| {
        while t
            .at(i)
            .is_some_and(|c| c.is_whitespace() && c != '\n' && c != '\r')
        {
            i += 1;
        }
        i
    };
    let separator = skip_inline_space(first.end);
    if !matches!(t.at(separator), Some('-' | '‐' | '‑' | '–')) {
        return None;
    }
    let suffix = skip_inline_space(separator + 1);
    let end = t.word_end(suffix)?;
    let word = t.folded(suffix, end);
    let kind = candidates.find(|kind| kind.words[1] == word)?;
    Some((end, kind))
}

type TypePatterns = HashMap<&'static str, Vec<(usize, &'static TypePattern)>>;

fn index_patterns(kinds: impl Iterator<Item = &'static TypePattern>) -> TypePatterns {
    let mut index = TypePatterns::new();
    for (order, kind) in kinds.enumerate() {
        if let Some(&first) = kind.words.first() {
            index.entry(first).or_default().push((order, kind));
        }
    }
    index
}

fn type_patterns(context: TypeContext) -> &'static TypePatterns {
    static NORMATIVE: OnceLock<TypePatterns> = OnceLock::new();
    static JUDICIAL: OnceLock<TypePatterns> = OnceLock::new();
    match context {
        TypeContext::Normative => NORMATIVE.get_or_init(|| index_patterns(NORMATIVE_TYPES.iter())),
        TypeContext::Judicial => JUDICIAL.get_or_init(|| {
            // Later patterns win ties. Judicial patterns take precedence over the fallback.
            index_patterns(
                NORMATIVE_TYPES
                    .iter()
                    .filter(|kind| kind.family == IdentityFamily::Judicial)
                    .chain(JUDICIAL_TYPES),
            )
        }),
    }
}

fn longest_type(
    first: Word,
    remaining: impl Iterator<Item = Word>,
    context: TypeContext,
) -> Option<(usize, &'static TypePattern)> {
    let index = type_patterns(context);
    let singular = first
        .folded
        .strip_suffix('s')
        .filter(|word| word.len() > 2)
        .and_then(|word| index.get(word));
    let candidates = index
        .get(first.folded.as_str())
        .into_iter()
        .chain(singular)
        .flatten();
    let longest = candidates.clone().map(|(_, kind)| kind.words.len()).max()?;
    let mut words = Vec::with_capacity(longest);
    words.push(first);
    words.extend(remaining.take(longest - 1));
    candidates
        .filter_map(|(order, kind)| {
            match_type_words(&words, kind.words).map(|end| (end, order, kind))
        })
        .max_by_key(|(end, order, _)| (*end, **order))
        .map(|(end, _, kind)| (end, *kind))
}

/// The document type of the act named at `p`, if any.
pub fn match_type(t: &Text, p: usize, ctx: TypeContext) -> Option<TypeMention> {
    let p = t.skip_ws(p);
    if p > 0 && t.chars[p - 1].is_alphanumeric() {
        return None;
    }
    let mut words = t.words(p);
    if let Some(first) = words.next() {
        if ctx == TypeContext::Normative {
            if let Some((end, kind)) = hyphenated_type(t, &first) {
                let mut mention = doc_type(t, p, end, kind);
                mention.reading.plural = false;
                return Some(mention);
            }
        }
        if let Some((end, kind)) = longest_type(first, words, ctx) {
            return Some(doc_type(t, p, end, kind));
        }
    }
    if ctx == TypeContext::Normative {
        for (abbr, k) in ABBREVIATED_TYPES {
            let n = abbr.chars().count();
            if t.starts_with_folded(p, abbr) && !t.at(p + n).is_some_and(|c| c.is_alphabetic()) {
                return Some(doc_type(t, p, p + n, k));
            }
        }
        let e = t.match_phrase(p, BARE_ORDER.words)?;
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
