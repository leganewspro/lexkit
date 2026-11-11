//! Citation detection: the acts a free text names, and what it says about them.
//!
//! `scan` reads a statement (a title, a visa, the `État` part of a source
//! line, a paragraph) and returns every act it names with a kind, numbers
//! and a date, each with its span in code points. A relation phrase before a
//! cited act tells what this text does to it, or what it did to this text,
//! following the platform's relation induction rules:
//!
//! - a finite verb (« abroge ») and « Vu » speak about this text wherever they stand;
//! - a participle (« modifiant ») speaks about this text only before any other text is named;
//! - a phrase right after a cited act (« telle que modifiée par ») describes that act, not this text;
//! - a scope word between the phrase and the cited act (« les articles 3 et 4 du ») makes the effect partial.
//!
//! Detection never decides which Work a citation is: `WorkIndex` does that.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

use crate::acts::{
    assemble, attached_at, date_after_name, match_type, parse_zone, skip_determiners, KindContext,
};
use crate::identity::platform_fingerprint;
use crate::model::{Act, ReferenceKind, Span};
use crate::relation_phrase::{
    is_scope_adverb, partial_of, relation_phrases, Direction, RelationPhrase, SCOPE_WORDS,
};
use crate::text::Text;

/// What the statement is: a title names itself first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statement {
    /// A title: the act it opens with is this text.
    Title,
    /// Any other text about this text (a source line, a visa, a paragraph).
    Text,
}

/// What a cited act is to this text.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CitedRelation {
    /// Platform Relation Type, made partial by a scope (`partially-repeals`).
    pub relation_type: &'static str,
    pub direction: Direction,
    pub phrase: String,
    pub phrase_span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CitationRole {
    /// The act the title is the title of.
    #[serde(rename = "self")]
    This,
    /// Another act the text names.
    Cited,
}

/// One act named in a text.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Citation {
    pub span: Span,
    pub raw: String,
    pub role: CitationRole,
    /// The specification's `document_type` value.
    pub document_type: Option<&'static str>,
    /// The platform Work Type key.
    pub work_type: Option<&'static str>,
    /// Canonical numbers, in text order.
    pub numbers: Vec<String>,
    /// The day, when the text states one.
    pub date: Option<String>,
    /// The Work a Markdown link points to (`/works/<uuid>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_work_id: Option<String>,
    /// The Identified Work fingerprint; `None` when number or date is missing.
    pub fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<CitedRelation>,
    /// Works of the index this citation resolves to (filled by `WorkIndex::resolve_all`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_work_id: Option<String>,
}

impl Citation {
    /// Whether the citation carries enough to find its act: a number and a day, or a link.
    pub fn is_identifiable(&self) -> bool {
        self.fingerprint.is_some() || self.linked_work_id.is_some()
    }
}

fn link_regex() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"\[([^\]]*)\]\(([^)\s]*/(?:works|articles)/([0-9a-fA-F-]{36})[^)]*)\)")
            .expect("link pattern")
    })
}

/// Acts named by a kind word, in text order.
fn named_acts(t: &Text) -> Vec<Citation> {
    let mut out: Vec<Citation> = Vec::new();
    let mut i = 0;
    while i < t.len() {
        if t.word_end(i).is_none() {
            i += 1;
            continue;
        }
        let Some(dt) = match_type(t, i, KindContext::Normative) else {
            i = t.word_end(i).unwrap_or(i + 1);
            continue;
        };
        let type_end = dt.m.end().unwrap_or(i);
        let mut zone = parse_zone(t, type_end);
        if zone.dates.is_empty() && !attached_at(t, i) {
            if let Some((d, e)) = date_after_name(t, zone.end.max(type_end)) {
                zone.dates.push((zone.refs.len().checked_sub(1), d));
                zone.end = e;
            }
        }
        let end = t.trim_end(i, zone.end.max(type_end));
        let a = assemble(t, zone, ReferenceKind::Number, None);
        let act = Act {
            act_id: String::new(),
            role: crate::model::Role::Related,
            relations: vec![],
            relation_span: None,
            document_type: dt,
            references: a.references,
            date: a.date,
        };
        let numbers: Vec<String> = act.numbers().into_iter().map(str::to_string).collect();
        let date = act.day().map(str::to_string);
        // A kind word alone (« la loi », « le présent arrêté ») names no act.
        let is_constitution = act.document_type.value == Some("constitution");
        if !numbers.is_empty() || date.is_some() || is_constitution {
            out.push(Citation {
                span: (i, end),
                raw: t.slice(i, end),
                role: CitationRole::Cited,
                document_type: act.document_type.value,
                work_type: act.document_type.work_type,
                fingerprint: platform_fingerprint(&numbers, date.as_deref()),
                numbers,
                date,
                linked_work_id: None,
                relation: None,
                resolved_work_id: None,
            });
        }
        i = end.max(i + 1);
    }
    out
}

/// Acts named by a Markdown link to a Work.
fn linked_acts(text: &str, t: &Text) -> Vec<Citation> {
    // Regex offsets are bytes; map them to code points.
    let byte_to_cp: Vec<usize> = {
        let mut v = Vec::with_capacity(text.len() + 1);
        for (cp, c) in text.chars().enumerate() {
            for _ in 0..c.len_utf8() {
                v.push(cp);
            }
        }
        v.push(t.len());
        v
    };
    link_regex()
        .captures_iter(text)
        .map(|c| {
            let m = c.get(0).unwrap();
            let (s, e) = (byte_to_cp[m.start()], byte_to_cp[m.end()]);
            let label = Text::new(&c[1]);
            let dt = match_type(&label, 0, KindContext::Normative);
            Citation {
                span: (s, e),
                raw: t.slice(s, e),
                role: CitationRole::Cited,
                document_type: dt.as_ref().and_then(|d| d.value),
                work_type: dt.as_ref().and_then(|d| d.work_type),
                numbers: vec![],
                date: None,
                linked_work_id: Some(c[3].to_lowercase()),
                fingerprint: None,
                relation: None,
                resolved_work_id: None,
            }
        })
        .collect()
}

/// Whether `[s, e)` holds only light punctuation and « tel(le)(s) que ».
fn describes_previous(t: &Text, s: usize, e: usize) -> bool {
    let gap = t.folded(s, e);
    let words: Vec<&str> = gap
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    // « …, telle que modifiée par »: the phrase describes a text named before it,
    // however long that text's own subject clause runs.
    let qualifies = matches!(
        words.as_slice(),
        [.., "tel" | "telle" | "tels" | "telles", "que"]
    );
    qualifies || matches!(words.as_slice(), [] | ["ainsi"])
}

/// A clause ends at `;`, a line break, or a sentence stop before a capital.
fn clause_breaks(t: &Text, s: usize, e: usize) -> bool {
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
fn clause_start(t: &Text, pos: usize) -> usize {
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

/// Folded tokens of `[s, e)`: words and numbers, commas, and `|` for a stronger stop.
fn tokens(t: &Text, s: usize, e: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let fold = &t.fold[s..e];
    for (i, &c) in fold.iter().enumerate() {
        if crate::text::is_combining(c) {
            continue;
        }
        // A hyphen between letters is part of the word (`sous-section`).
        let inner_hyphen =
            c == '-' && !cur.is_empty() && fold.get(i + 1).is_some_and(|n| n.is_alphabetic());
        if c.is_alphanumeric() || inner_hyphen {
            cur.push(c);
            continue;
        }
        if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        // The dot of an abbreviation (`art. 3`, `al. 2`) is no boundary.
        let abbreviation = c == '.'
            && out
                .last()
                .is_some_and(|w: &String| matches!(w.as_str(), "art" | "arts" | "al" | "als"));
        if c == ',' {
            out.push(",".into());
        } else if !abbreviation && matches!(c, ':' | ';' | '.' | '(' | ')' | '-' | '–' | '—') {
            // A boundary: `Article 2 : Le Décret …` heads this text's article.
            out.push("|".into());
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// A noun that names a part of a text. The adverbs of the list modify a phrase instead.
fn is_scope_word(w: &str) -> bool {
    !is_scope_adverb(w) && SCOPE_WORDS.contains(&w)
}

/// Whether a restricting adverb sits inside the phrase (« abrogé partiellement
/// par »). After the phrase, « abroge uniquement le décret … » names which act,
/// not which part, and « notamment » (« in particular ») lists examples.
fn restricted(t: &Text, p: &RelationPhrase) -> bool {
    tokens(t, p.span.0, p.span.1)
        .iter()
        .any(|w| is_scope_adverb(w) && w != "notamment")
}

/// A scope attached to the cited act starting at `act_start`: « les articles 3
/// et 4 du Décret », « certaines dispositions de l'ordonnance-loi », « le titre
/// VI de la Loi ». A scope further away (« toutes les dispositions contraires…,
/// notamment le Décret ») does not narrow the act.
fn attached_scope(t: &Text, act_start: usize) -> bool {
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
fn scope_before(t: &Text, phrase_start: usize) -> bool {
    tokens(t, unit_start(t, phrase_start), phrase_start)
        .iter()
        .any(|w| is_scope_word(w))
}

/// Whether « tel(le)(s) que » comes right before `pos`.
fn after_tel_que(t: &Text, pos: usize) -> bool {
    let toks = tokens(t, pos.saturating_sub(24), pos);
    matches!(
        toks.iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice(),
        [.., "tel" | "telle" | "tels" | "telles", "que"]
    )
}

fn effect(t: &Text, p: &RelationPhrase, act_start: usize) -> CitedRelation {
    let partial = restricted(t, p)
        || match p.direction {
            Direction::Outgoing => attached_scope(t, act_start),
            Direction::Incoming => scope_before(t, p.span.0),
        };
    let relation_type = if partial {
        partial_of(p.relation_type).unwrap_or(p.relation_type)
    } else {
        p.relation_type
    };
    CitedRelation {
        relation_type,
        direction: p.direction,
        phrase: p.raw.clone(),
        phrase_span: p.span,
    }
}

/// The relation phrase that governs the citation at `idx`, if any.
fn governing(
    t: &Text,
    phrases: &[RelationPhrase],
    cites: &[Citation],
    idx: usize,
) -> Option<CitedRelation> {
    let c = &cites[idx];
    let named_before = |p: &RelationPhrase, cited_only: bool| {
        cites.iter().take(idx).any(|o| {
            (!cited_only || o.role == CitationRole::Cited)
                && o.span.1 <= p.span.0
                && !clause_breaks(t, o.span.1, p.span.0)
        })
    };
    // The nearest phrase before the citation, in the same clause. A phrase
    // after « tel que » with no act named before it (« Vu tel que modifié … le
    // décret … ») says what happened to the act, so the phrase before it governs.
    let p = phrases
        .iter()
        .rev()
        .filter(|p| p.span.1 <= c.span.0 && !clause_breaks(t, p.span.1, c.span.0))
        .find(|p| !(after_tel_que(t, p.span.0) && !named_before(p, false)))?;
    // A passive phrase after a named act acts on that act, not on what follows.
    if p.passive && named_before(p, true) {
        return None;
    }
    // Another phrase or a cited act between them ends its reach,
    // except acts listed after the same phrase (« abroge la loi X et le décret Y »).
    let listed = cites
        .iter()
        .take(idx)
        .filter(|o| o.span.0 >= p.span.1 && o.role == CitationRole::Cited)
        .all(|o| !clause_breaks(t, o.span.1, c.span.0));
    if !listed {
        return None;
    }
    // A phrase right after a cited act describes that act (« X, modifié par Y »).
    let prev_named = cites.iter().take(idx).rfind(|o| o.span.1 <= p.span.0);
    if let Some(prev) = prev_named {
        let about_previous = describes_previous(t, prev.span.1, p.span.0);
        if about_previous && prev.role == CitationRole::Cited {
            return None;
        }
        // A participle after a named act, other than this text, describes that act.
        if p.participial && prev.role == CitationRole::Cited {
            return None;
        }
    }
    Some(effect(t, p, c.span.0))
}

/// Acts a passive phrase acts on: those named before it in its clause, with no
/// other phrase before them (« L'Ordonnance n° … ainsi que toutes les
/// dispositions contraires sont abrogées »).
fn passive_targets(t: &Text, phrases: &[RelationPhrase], cites: &mut [Citation]) {
    for p in phrases.iter().filter(|p| p.passive) {
        let start = clause_start(t, p.span.0);
        for c in cites.iter_mut() {
            let before = c.span.0 >= start && c.span.1 <= p.span.0;
            let free = !phrases
                .iter()
                .any(|o| o.span.0 >= start && o.span.1 <= c.span.0);
            if c.role == CitationRole::Cited && c.relation.is_none() && before && free {
                c.relation = Some(effect(t, p, c.span.0));
            }
        }
    }
}

/// Every act `text` names, with the relation each one has to this text.
pub fn scan(text: &str, statement: Statement) -> Vec<Citation> {
    let t = Text::new(text);
    let links = linked_acts(text, &t);
    let mut cites: Vec<Citation> = named_acts(&t)
        .into_iter()
        .filter(|c| {
            !links
                .iter()
                .any(|l| l.span.0 <= c.span.0 && c.span.1 <= l.span.1)
        })
        .collect();
    cites.extend(links);
    cites.sort_by_key(|c| c.span.0);

    if statement == Statement::Title {
        // The title's own act is where the title parser puts its primary act,
        // which a judicial title names after the parties.
        let rec = crate::title::parse_title(text, &crate::title::Options::default());
        let own = rec
            .primary()
            .and_then(|a| a.document_type.m.start())
            .unwrap_or_else(|| skip_determiners(&t, t.skip_ws(0)));
        if let Some(c) = cites
            .iter_mut()
            .find(|c| c.span.0 <= own && own < c.span.1.max(c.span.0 + 1))
        {
            c.role = CitationRole::This;
        }
    }

    let phrases = relation_phrases(&t);
    for i in 0..cites.len() {
        if cites[i].role == CitationRole::Cited {
            cites[i].relation = governing(&t, &phrases, &cites, i);
        }
    }
    passive_targets(&t, &phrases, &mut cites);
    cites
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_names_itself_then_the_amended_act() {
        let c = scan(
            "Loi n° 26/017 du 30 juin 2026 modifiant et complétant la loi n°17/001 du 08 février 2017 fixant les règles",
            Statement::Title,
        );
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].role, CitationRole::This);
        assert_eq!(c[1].numbers, vec!["17/001"]);
        assert_eq!(c[1].date.as_deref(), Some("2017-02-08"));
        assert_eq!(c[1].fingerprint.as_deref(), Some("17/001|2017-02-08"));
        let r = c[1].relation.as_ref().unwrap();
        assert_eq!(
            (r.relation_type, r.direction),
            ("amends", Direction::Outgoing)
        );
    }

    #[test]
    fn incoming_relation_in_a_source_line() {
        let c = scan(
            "Abrogé par l'Arrêté ministériel n° 011/CAB/MIN/2018 du 29 janvier 2018",
            Statement::Text,
        );
        let r = c[0].relation.as_ref().unwrap();
        assert_eq!(
            (r.relation_type, r.direction),
            ("repeals", Direction::Incoming)
        );
        assert_eq!(c[0].work_type, Some("ministerial-order"));
    }

    #[test]
    fn a_participle_after_a_cited_act_describes_that_act() {
        let c = scan(
            "Revoit l'ordonnance-loi 004-2012 du 21 septembre 2012 modifiant et complétant certaines dispositions de l'ordonnance-loi 69-009 du 10 février 1969",
            Statement::Text,
        );
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].relation.as_ref().unwrap().relation_type, "amends");
        assert!(c[1].relation.is_none());
    }

    #[test]
    fn scope_makes_the_effect_partial() {
        let c = scan(
            "abrogeant les articles 3 et 4 du Décret n° 13/015 du 29 mai 2013",
            Statement::Text,
        );
        assert_eq!(
            c[0].relation.as_ref().unwrap().relation_type,
            "partially-repeals"
        );
    }

    #[test]
    fn visas_are_based_on_and_joint_numbers_are_one_act() {
        let c = scan(
            "Vu l'Arrêté interministériel n° 002/CAB/MIN/ECN-T/2013 et 924/CAB/MIN/FINANCES/2013 du 5 août 2013 ;",
            Statement::Text,
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].numbers.len(), 2);
        assert_eq!(c[0].relation.as_ref().unwrap().relation_type, "based-on");
    }

    #[test]
    fn a_bare_kind_word_is_not_a_citation() {
        assert!(scan("Le présent arrêté entre en vigueur", Statement::Text).is_empty());
    }

    #[test]
    fn markdown_links_name_their_work() {
        let c = scan(
            "Vu la [Loi n° 16-009](/works/018775ca-4dfb-72e0-8cd6-d846d65adca8) ;",
            Statement::Text,
        );
        assert_eq!(c.len(), 1);
        assert_eq!(
            c[0].linked_work_id.as_deref(),
            Some("018775ca-4dfb-72e0-8cd6-d846d65adca8")
        );
        assert_eq!(c[0].relation.as_ref().unwrap().relation_type, "based-on");
    }
}
