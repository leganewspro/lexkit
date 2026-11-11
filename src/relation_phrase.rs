//! Relation phrases: the words a French legal text uses to say how it relates
//! to another text (« modifiant », « abrogé par », « Vu »).
//!
//! The catalogue is the platform's `RelationInductionCatalogue`, written for
//! the folded copy of a text (lower case, no accents), so one pattern covers
//! `abrogé`, `Abrogé` and `ABROGE`. Two voices exist: an outgoing phrase says
//! this text acts on the cited one (« X abroge Y »), an incoming phrase says
//! the cited text acts on this one (« X, abrogé par Y »). A participle
//! (« modifiant ») only speaks about this text before any text is named.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

use crate::model::Span;
use crate::text::Text;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// This text acts on the cited text.
    Outgoing,
    /// The cited text acts on this text.
    Incoming,
}

/// A relation phrase found in a text.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RelationPhrase {
    /// Platform Relation Type (`amends`, `repeals`, `based-on`, …).
    pub relation_type: &'static str,
    pub direction: Direction,
    #[serde(skip)]
    pub participial: bool,
    /// A passive phrase (« … sont abrogées », « est modifié comme suit »): this
    /// text acts on the act named before it in the clause, or after it when
    /// the clause opens with the phrase (« Sont abrogées l'Ordonnance … »).
    #[serde(skip)]
    pub passive: bool,
    pub span: Span,
    pub raw: String,
}

const AMEND: &str =
    r"(?:(?:modifi|complet|amend|rectifi|prorog|revis|actualis)ee?s?|revu(?:e|es|s)?)";
const ADVERB: &str = r"(?:successivement|respectivement|ensuite|ulterieurement|express?ement|tacitement|implicitement|integralement|totalement|partiellement)";
const OF: &str = r"(?:de|du|des|d')";

struct Entry {
    regex: Regex,
    relation_type: &'static str,
    direction: Direction,
    participial: bool,
    passive: bool,
}

fn catalogue() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        use Direction::*;
        let rows: Vec<(String, &'static str, Direction, bool)> = vec![
            (format!(r"\b{AMEND}(?:\s*(?:,|/|et|puis)\s*{AMEND})*\s+(?:{ADVERB}\s+)*par\b"), "amends", Incoming, false),
            (format!(r"\b(?:abrog|supprim|rapport|annul|retir|revoqu)ee?s?(?:\s+{ADVERB})*\s+par\b"), "repeals", Incoming, false),
            (r"\babrogation\s+(?:expresse\s+)?par\b|\brendue?s?\s+caduques?\s+par\b".into(), "repeals", Incoming, false),
            (format!(r"\b(?:remplac|substitu)ee?s?(?:\s+{ADVERB})*\s+par\b"), "replaces", Incoming, false),
            (format!(r"\bratifiee?s?(?:\s+{ADVERB})*\s+par\b|\bratification\s+(?:autorisee\s+)?par\b|\b(?:adhesion|autorisation\s+d'adhesion)\s+(?:autorisee\s+)?par\b"), "ratifies", Incoming, false),
            (r"\b(?:mis(?:e|es)?\s+en\s+(?:application|o?euvre|ouvre)|executee?s?|appliquee?s?|rendu(?:e|es|s)?\s+executoires?)\s+par\b".into(), "implements", Incoming, false),
            (r"\binterpretee?s?\s+par\b".into(), "interprets", Incoming, false),
            (r"\b(?:consolid|codifi|coordonn)ee?s?\s+par\b".into(), "consolidates", Incoming, false),
            (r"\babrog(?:e|ent)\b|\bsupprim(?:e|ent)\b".into(), "repeals", Outgoing, false),
            (format!(r"\babrogeant\b|\bsupprimant\b|\brapportant\b|\babrogation\s+(?:expresse\s+)?{OF}|\bportant\s+retrait\s+{OF}"), "repeals", Outgoing, true),
            (r"\bmodifi(?:e|ent)\b|\bcomplete(?:nt)?\b|\brectifi(?:e|ent)\b|\bprorog(?:e|ent)\b|\brevis(?:e|ent)\b|\brevo(?:it|ient)\b|\ba\s+revu\b|\bont\s+revu\b".into(), "amends", Outgoing, false),
            (format!(r"\bmodifiant\b|\bcompletant\b|\brectifiant\b|\bprorogeant\b|\brevisant\b|\brevoyant\b|\bportant\s+(?:modification|revision|rectification|prorogation|complement)\s+{OF}"), "amends", Outgoing, true),
            (r"\bremplac(?:e|ent)\b".into(), "replaces", Outgoing, false),
            (r"\bremplacant\b|\bremplacement\b|\bportant\s+remplacement\b".into(), "replaces", Outgoing, true),
            (r"\bratifi(?:e|ent)\b|\bautorise\s+la\s+ratification\b".into(), "ratifies", Outgoing, false),
            (r"\bratifiant\b|\bportant\s+ratification\b|\bautorisant\s+(?:la\s+)?ratification\b|\bautorisant\s+l'adhesion\b|\bportant\s+adhesion\b".into(), "ratifies", Outgoing, true),
            (format!(r"\bportant\s+mesures?\s+d'(?:execution|application)\b|\bfixant\s+les\s+modalites?\s+d'(?:application|execution)\b|\bpris(?:e|es)?\s+en\s+(?:application|execution)\b|\ben\s+(?:application|execution)\s+{OF}|\brendant\s+executoires?\b|\bportant\s+(?:application|execution)\b"), "implements", Outgoing, true),
            (format!(r"\bfait\s+application\s+{OF}"), "applies", Outgoing, false),
            (format!(r"\bfaisant\s+application\s+{OF}"), "applies", Outgoing, true),
            (r"\binterpret(?:e|ent)\b".into(), "interprets", Outgoing, false),
            (format!(r"\binterpretant\b|\ben\s+interpretation\s+{OF}"), "interprets", Outgoing, true),
            (r"\b(?:codifi|consolid)(?:e|ent)\b".into(), "consolidates", Outgoing, false),
            (r"\b(?:codifi|consolid)ant\b|\bportant\s+(?:codification|coordination|consolidation)\b".into(), "consolidates", Outgoing, true),
            (r"\bvu\b".into(), "based-on", Outgoing, false),
            (format!(r"\bsur\s+(?:la\s+)?base\s+{OF}|\bsur\s+le\s+fondement\s+{OF}|\bfondee?\s+sur\b|\ben\s+vertu\s+{OF}|\bconformement\s+(?:a|au|aux)\b|\baux\s+termes\s+{OF}"), "based-on", Outgoing, true),
        ];
        // Passive voice of this text's own operations. Followed by « par », the
        // same words are incoming (« sont abrogées par le décret … »), and are skipped here.
        let passive: Vec<(String, &'static str)> = vec![
            (r"\b(?:est|sont)\s+(?:(?:ainsi|donc|egalement|expressement)\s+)?(?:abrog|rapport|annul|retir|supprim)ee?s?\b".into(), "repeals"),
            (format!(r"\b(?:est|sont)\s+(?:(?:ainsi|donc|egalement)\s+)?{AMEND}(?:\s*(?:,|et)\s*{AMEND})*\b"), "amends"),
            (r"\b(?:est|sont)\s+(?:(?:ainsi|donc|egalement)\s+)?(?:remplac|substitu)ee?s?\b".into(), "replaces"),
        ];
        let entry = |p: &str, relation_type, direction, participial, passive| Entry {
            regex: Regex::new(&format!("(?i){p}")).expect("relation phrase pattern"),
            relation_type,
            direction,
            participial,
            passive,
        };
        rows.into_iter()
            .map(|(p, relation_type, direction, participial)| entry(&p, relation_type, direction, participial, false))
            .chain(passive.into_iter().map(|(p, relation_type)| entry(&p, relation_type, Outgoing, false, true)))
            .collect()
    })
}

fn followed_by_par() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(&format!(r"^\s+(?:{ADVERB}\s+)*par\b")).expect("par pattern"))
}

/// Every relation phrase of `t`, without overlaps (the earliest, then the longest, wins),
/// with neighbouring phrases of the same effect merged (« modifie et complète »).
pub fn relation_phrases(t: &Text) -> Vec<RelationPhrase> {
    let (folded, map) = t.folded_with_offsets();
    let mut found: Vec<RelationPhrase> = Vec::new();
    for e in catalogue() {
        for m in e.regex.find_iter(&folded) {
            if e.passive && followed_by_par().is_match(&folded[m.end()..]) {
                continue;
            }
            let (s, end) = (map[m.start()], map[m.end()]);
            found.push(RelationPhrase {
                relation_type: e.relation_type,
                direction: e.direction,
                participial: e.participial,
                passive: e.passive,
                span: (s, end),
                raw: t.slice(s, end),
            });
        }
    }
    found.sort_by(|a, b| a.span.0.cmp(&b.span.0).then(b.span.1.cmp(&a.span.1)));
    let mut kept: Vec<RelationPhrase> = Vec::new();
    for f in found {
        if kept.last().is_some_and(|k| f.span.0 < k.span.1) {
            continue;
        }
        if let Some(last) = kept.last_mut() {
            let gap = t.folded(last.span.1, f.span.0);
            let joinable = matches!(gap.trim(), "" | "," | "et" | "puis");
            if last.relation_type == f.relation_type && last.direction == f.direction && joinable {
                last.span.1 = f.span.1;
                last.raw = t.slice(last.span.0, last.span.1);
                last.participial = last.participial && f.participial;
                continue;
            }
        }
        kept.push(f);
    }
    kept
}

/// Words that narrow an effect to a part of a text (« les articles 3 et 4 »).
///
/// The nouns name the part. The adverbs at the end modify the relation phrase
/// itself (« abrogé partiellement par »): `citation` reads them there, not as
/// a part, and « notamment » (« in particular ») never narrows an effect.
pub const SCOPE_WORDS: &[&str] = &[
    // Major structural subdivisions.
    "livre",
    "livres",
    "partie",
    "parties",
    "titre",
    "titres",
    "chapitre",
    "chapitres",
    "section",
    "sections",
    "sous-section",
    "sous-sections",
    "paragraphe",
    "paragraphes",
    "subdivision",
    "subdivisions",
    // Subdivisions of articles and textual components.
    "article",
    "articles",
    "art",
    "arts",
    "alinea",
    "alineas",
    "al",
    "als",
    "point",
    "points",
    "tiret",
    "tirets",
    "item",
    "items",
    "phrase",
    "phrases",
    "tableau",
    "tableaux",
    "annexe",
    "annexes",
    "intitule",
    "intitules",
    // Provisions, clauses and stipulations.
    "disposition",
    "dispositions",
    "clause",
    "clauses",
    "stipulation",
    "stipulations",
    // Adverbs that restrict the scope.
    "partiellement",
    "notamment",
    "uniquement",
    "exclusivement",
];

/// The adverbs of `SCOPE_WORDS`, which modify a phrase instead of naming a part.
pub fn is_scope_adverb(w: &str) -> bool {
    w.ends_with("ment") && SCOPE_WORDS.contains(&w)
}

/// The partial Relation Type of a narrowed effect, when the platform has one.
pub fn partial_of(relation_type: &str) -> Option<&'static str> {
    match relation_type {
        "amends" => Some("partially-amends"),
        "repeals" => Some("partially-repeals"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(s: &str) -> Vec<(&'static str, Direction, String)> {
        relation_phrases(&Text::new(s))
            .into_iter()
            .map(|p| (p.relation_type, p.direction, p.raw))
            .collect()
    }

    #[test]
    fn incoming_phrases() {
        assert_eq!(
            kinds("Abrogé par le Décret n° 18/027 du 14 juillet 2018"),
            vec![("repeals", Direction::Incoming, "Abrogé par".into())]
        );
        assert_eq!(
            kinds("modifié et complété par la Loi"),
            vec![(
                "amends",
                Direction::Incoming,
                "modifié et complété par".into()
            )]
        );
    }

    #[test]
    fn outgoing_phrases_merge() {
        assert_eq!(
            kinds("modifie et complète l'Instruction"),
            vec![("amends", Direction::Outgoing, "modifie et complète".into())]
        );
        assert_eq!(kinds("Vu la Loi")[0].0, "based-on");
    }
}
