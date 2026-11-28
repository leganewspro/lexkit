//! Citation detection: the acts a free text names, and what it says about them.
//!
//! `scan` reads a statement (a title, a visa, the `État` part of a source
//! line, a paragraph) and returns every act it names with a document type, numbers
//! and a date, each with its span in code points. Three collaborators do the work:
//!
//! - `finder` finds the acts the text names, by a document type or a Markdown link;
//! - `phrases` finds the relation phrases (« modifiant », « abrogé par », « Vu »);
//! - `governance` decides which phrase speaks about which act, with `scope`
//!   deciding whether the effect is partial.
//!
//! Detection never decides which Work a citation is: `WorkIndex` does that.

use crate::reading::operator::skip_determiners;
use crate::record::Span;
use crate::text::Text;
use serde::Serialize;

mod finder;
mod governance;
mod phrases;
mod scope;

pub use phrases::{relation_phrases, Direction, RelationPhrase};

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
    /// Every identity key the cited act can have in the corpus: its numbers and day with each Work
    /// Type the cited type can designate and each legal order. Empty when the citation names no
    /// number or no whole day. A Work whose title has one of these keys can be the act.
    pub keys: Vec<String>,
    /// The keys that name no type, for a citation whose type is wrong or too coarse; accepted only
    /// when one Work has the key. Empty when `keys` is.
    pub loose_keys: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<CitedRelation>,
    /// Works of the index this citation resolves to (filled by `WorkIndex::resolve_all`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_work_id: Option<String>,
}

impl Citation {
    /// Whether the citation carries enough to find its act: a number and a day, or a link.
    pub fn is_identifiable(&self) -> bool {
        !self.keys.is_empty() || !self.loose_keys.is_empty() || self.linked_work_id.is_some()
    }
}

/// Every act `text` names, with the relation each one has to this text.
pub fn scan(text: &str, statement: Statement) -> Vec<Citation> {
    let t = Text::new(text);
    let mut cites = finder::find(text, &t);
    if statement == Statement::Title {
        mark_own_act(text, &t, &mut cites);
    }
    governance::attach_relations(&t, &mut cites);
    cites
}

/// In a title, the act the title is about: where the title parser puts its
/// primary act, which a judicial title names after the parties.
fn mark_own_act(text: &str, t: &Text, cites: &mut [Citation]) {
    let rec = crate::title::parse_title(text, &crate::title::Options::default());
    let own = rec
        .primary()
        .and_then(|a| a.document_type.m.start())
        .unwrap_or_else(|| skip_determiners(t, t.skip_ws(0)));
    if let Some(c) = cites
        .iter_mut()
        .find(|c| c.span.0 <= own && own < c.span.1.max(c.span.0 + 1))
    {
        c.role = CitationRole::This;
    }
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
        assert!(c[1]
            .keys
            .contains(&"legislation|law|17/001|2017-02-08|CD".to_string()));
        let r = c[1].relation.as_ref().unwrap();
        assert_eq!(
            (r.relation_type, r.direction),
            ("amends", Direction::Outgoing)
        );
    }

    #[test]
    fn compounds_keep_both_type_words_across_a_spaced_hyphen() {
        for spelling in [
            "Ordonnance - loi",
            "Ordonnance- loi",
            "Ordonnance -loi",
            "Décret–loi",
        ] {
            let text = format!("Vu l'{spelling} n° 22/008 du 25 février 2022");
            let citations = scan(&text, Statement::Text);
            assert_eq!(citations.len(), 1, "{spelling}");
            let citation = &citations[0];
            let expected_type = if spelling.starts_with("Décret") {
                "decree-law"
            } else {
                "ordinance-law"
            };
            assert_eq!(citation.work_type, Some(expected_type), "{spelling}");
            assert!(citation.raw.starts_with(spelling), "{spelling}");
            assert_eq!(citation.date.as_deref(), Some("2022-02-25"));
        }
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
    fn every_visa_of_a_body_is_based_on_even_after_a_visa_that_ends_at_a_semicolon() {
        let body = "Vu la Constitution ;\nVu la loi n° 10-013 du 28 juillet 2010 ;\nVu le décret n° 11/05 du 3 mars 2011.";
        let c = scan(body, Statement::Text);
        let relations: Vec<_> = c
            .iter()
            .map(|c| c.relation.as_ref().map(|r| r.relation_type))
            .collect();
        assert_eq!(c.len(), 3);
        assert!(
            relations.iter().all(|r| *r == Some("based-on")),
            "{relations:?}"
        );
    }

    #[test]
    fn a_visa_after_telle_que_modifiee_par_is_still_based_on() {
        let body = "Vu la loi organique n° 10-013 du 28 juillet 2010, telle que modifiée par la loi n° 13-012 du 19 avril 2013 ;\nVu le décret n° 11/05 du 3 mars 2011 ;";
        let c = scan(body, Statement::Text);
        assert_eq!(c.len(), 3);
        assert_eq!(
            c[0].relation.as_ref().map(|r| r.relation_type),
            Some("based-on")
        );
        // The amending law is not a visa: the phrase describes the first law.
        assert!(c[1].relation.is_none());
        assert_eq!(
            c[2].relation.as_ref().map(|r| r.relation_type),
            Some("based-on")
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
        let first = "[Loi n° 16-009](/works/018775ca-4dfb-72e0-8cd6-d846d65adca8)";
        let second = "[Arrêté](/works/018775ca-4dfb-72e0-8cd6-d846d65adca9)";
        let text = format!("Énoncé. Vu la {first} ; après avoir étudié aussi {second}.");
        let c = scan(&text, Statement::Text);
        assert_eq!(c.len(), 2);
        for (citation, raw) in c.iter().zip([first, second]) {
            let start = text[..text.find(raw).unwrap()].chars().count();
            assert_eq!(citation.span, (start, start + raw.chars().count()));
            assert_eq!(citation.raw, raw);
        }
        assert_eq!(
            c[0].linked_work_id.as_deref(),
            Some("018775ca-4dfb-72e0-8cd6-d846d65adca8")
        );
        assert_eq!(c[0].relation.as_ref().unwrap().relation_type, "based-on");
    }
}
