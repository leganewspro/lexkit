//! Closed word lists: document types, relation operators, subject introducers,
//! scope words, Jurisdictions, months and Work Types.
//!
//! All entries are folded (lower-case, no accents). Where several document types match
//! at one position, the longest phrase wins, so the order of a list does not
//! matter (`loi de finances rectificative` is not a `loi de finances`). Each entry
//! names both vocabularies it belongs to: the closed `document_type` value of
//! the annotation specification, and the Work Type key of the Leganews
//! platform, which is finer (an `arrêté départemental` is `other` for the
//! specification and `departmental-order` for the platform). The Work Types
//! themselves are the platform's data, generated into `work_types.rs`.
//!
//! Each list lives in its own file and is plain data: adding a word is adding a
//! line. The tests below check every list against the schema and the platform,
//! so a wrong entry fails `cargo test` (see `docs/lexicon.md`).

mod calendar;
mod jurisdiction_names;
mod jurisdictions;
mod operators;
mod rolls;
mod scope;
mod types;
mod words;
mod work_types;

pub use calendar::{MONTHS, MONTH_NAMES};
pub use jurisdiction_names::{JURISDICTION_ALIASES, JURISDICTION_OPENINGS};
pub use jurisdictions::PLATFORM_JURISDICTIONS;
pub use operators::{OPERATORS, PLATFORM_RELATION_TYPES};
pub use rolls::{
    canonical_case_number, display_case_number, is_known_roll, roll_code, roll_work_type,
    split_case_number, Roll, ROLLS,
};
pub use scope::{is_scope_adverb, SCOPE_WORDS};
pub use types::{ABBREVIATED_TYPES, BARE_ORDER, JUDICIAL_TYPES, NORMATIVE_TYPES};
pub use words::{COMMON_NOUN_TYPES, DETERMINERS, INTRODUCERS, MAKING, NAME_DESCRIBERS, NAME_STOPS};
pub use work_types::PLATFORM_WORK_TYPES;

/// The coarse family of an act (specification, section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    Legislation,
    Administrative,
    Judicial,
    Agreement,
    Unnumbered,
    Other,
    Unknown,
}

/// One way of naming a type of act: its words, the specification's
/// `document_type` value, its platform Work Type and its family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentType {
    pub words: &'static [&'static str],
    /// Value of the specification's closed `document_type` list.
    pub spec: &'static str,
    /// Work Type key of the platform (`taxonomy` of `work_types`).
    pub work_type: &'static str,
    pub family: Family,
}

/// Builds a [`DocumentType`]; named `kind` to keep the long lists short.
const fn kind(
    words: &'static [&'static str],
    spec: &'static str,
    work_type: &'static str,
    family: Family,
) -> DocumentType {
    DocumentType {
        words,
        spec,
        work_type,
        family,
    }
}

/// What an act does to the act it cites. Each operator names the relation
/// in the specification's list and the platform's Relation Type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operator {
    pub words: &'static [&'static str],
    pub spec: &'static str,
    pub relation_type: &'static str,
}

const fn op(
    words: &'static [&'static str],
    spec: &'static str,
    relation_type: &'static str,
) -> Operator {
    Operator {
        words,
        spec,
        relation_type,
    }
}

/// The broad branch of legal authority of a Jurisdiction (platform glossary).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JurisdictionBranch {
    Constitutional,
    Judicial,
    Administrative,
    International,
}

/// A Jurisdiction of the platform (`jurisdictions` table): a legal authority
/// or court system a decision is filed under. Generated into
/// `jurisdictions.rs` by `scripts/gen_jurisdictions.py`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Jurisdiction {
    /// The `taxonomy` key (`cour-commune-de-justice-et-d-arbitrage`).
    pub key: &'static str,
    /// The name as the platform writes it.
    pub name: &'static str,
    /// The folded words of the name, split on anything but letters and digits.
    pub words: &'static [&'static str],
    /// The short name without dots (`csj`), when no other Jurisdiction shares it.
    pub abbreviation: Option<&'static str>,
    pub branch: JurisdictionBranch,
}

impl Jurisdiction {
    /// The legal order its decisions belong to: the specification's
    /// `jurisdiction.value` (rule G10). `OHADA` for an international
    /// Jurisdiction (the CCJA), `CD` otherwise.
    pub fn legal_order(&self) -> &'static str {
        match self.branch {
            JurisdictionBranch::International => "OHADA",
            _ => "CD",
        }
    }

    /// The Jurisdiction the platform files under `key`.
    pub fn by_key(key: &str) -> Option<&'static Jurisdiction> {
        PLATFORM_JURISDICTIONS.iter().find(|j| j.key == key)
    }
}

/// The Work Kind of a Work Type (platform glossary): a norm or a decision of a court.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkKind {
    NormativeAct,
    CaseLaw,
}

/// A Work Type of the platform (`work_types` table): the kind of a text, such
/// as a law or a ruling. The platform and lexcite share this list; it is
/// generated into `work_types.rs` by `scripts/gen_work_types.py`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkType {
    /// The `taxonomy` key (`ministerial-order`).
    pub key: &'static str,
    /// The French name as the platform writes it (`Arrêté ministériel`).
    pub name: &'static str,
    pub kind: WorkKind,
    /// The key of the type it is a kind of (`order`), if any.
    pub parent: Option<&'static str>,
}

impl WorkType {
    /// The Work Type the platform files under `key`.
    pub fn by_key(key: &str) -> Option<&'static WorkType> {
        PLATFORM_WORK_TYPES.iter().find(|t| t.key == key)
    }
}

/// The French name of a Work Type, as the platform writes it.
pub fn work_type_label(key: &str) -> Option<&'static str> {
    WorkType::by_key(key).map(|t| t.name)
}

/// The Work Type a finer type is a kind of.
pub fn work_type_parent(key: &str) -> Option<&'static str> {
    WorkType::by_key(key).and_then(|t| t.parent)
}

fn is_ancestor(ancestor: &str, mut key: &str) -> bool {
    while let Some(parent) = work_type_parent(key) {
        if parent == ancestor {
            return true;
        }
        key = parent;
    }
    false
}

/// The Work Type keys a citation of `key` can designate: the type itself, the types it is a kind of,
/// and the finer types that are a kind of it (a citation of « l'arrêté » can name an arrêté
/// ministériel; a citation of an arrêté ministériel can name an act the corpus files as an arrêté).
pub fn related_work_types(key: &str) -> Vec<&'static str> {
    PLATFORM_WORK_TYPES
        .iter()
        .map(|t| t.key)
        .filter(|k| work_types_compatible(k, key))
        .collect()
}

/// The family of the acts a Work Type names, when a document type of the lexicon names it.
pub fn family_of_work_type(key: &str) -> Option<Family> {
    NORMATIVE_TYPES
        .iter()
        .chain(ABBREVIATED_TYPES.iter().map(|(_, k)| k))
        .chain(std::iter::once(&BARE_ORDER))
        .find(|k| k.work_type == key)
        .map(|k| k.family)
}

/// Whether two Work Type keys can name the same act: equal, or one is an
/// ancestor of the other (`arrêté` fits any `arrêté ministériel`, `loi` any `loi de finances rectificative`).
pub fn work_types_compatible(a: &str, b: &str) -> bool {
    a == b || is_ancestor(a, b) || is_ancestor(b, a)
}

/// The key itself when the platform holds it, else its nearest held ancestor.
pub fn held_work_type(key: &str) -> Option<&'static str> {
    let mut k = key;
    loop {
        if let Some(held) = WorkType::by_key(k) {
            return Some(held.key);
        }
        k = work_type_parent(k)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_document_type_names_a_platform_work_type() {
        for k in all_types() {
            assert!(
                WorkType::by_key(k.work_type).is_some(),
                "{:?} has Work Type {:?}, which the platform does not hold",
                k.words,
                k.work_type
            );
        }
    }

    #[test]
    fn a_judicial_document_type_names_a_case_law_work_type() {
        for k in all_types() {
            let kind = WorkType::by_key(k.work_type).map(|t| t.kind);
            assert_eq!(
                k.family == Family::Judicial,
                kind == Some(WorkKind::CaseLaw),
                "{:?} is {:?} but Work Type {:?} is {:?}",
                k.words,
                k.family,
                k.work_type,
                kind
            );
        }
    }

    #[test]
    fn every_parent_is_a_work_type_of_the_same_kind() {
        for t in PLATFORM_WORK_TYPES {
            if let Some(p) = t.parent {
                let parent = WorkType::by_key(p).unwrap_or_else(|| panic!("{}: no {p}", t.key));
                assert_eq!(parent.kind, t.kind, "{} and its parent {p}", t.key);
            }
        }
    }

    #[test]
    fn finer_types_fit_the_types_the_platform_holds() {
        assert!(work_types_compatible("amending-finance-law", "law"));
        assert!(work_types_compatible("order", "prefectural-order"));
        assert!(work_types_compatible(
            "constitutional-court-ruling",
            "court-ruling"
        ));
        assert!(!work_types_compatible("finance-law", "decree"));
        assert!(!work_types_compatible("presidential-decree", "ordinance"));
    }

    /// The `enum` of a property of the specification's JSON Schema.
    fn schema_enum(pointer: &str) -> Vec<String> {
        let schema: serde_json::Value =
            serde_json::from_str(include_str!("../../schema/annotation.schema.v1.json")).unwrap();
        schema
            .pointer(pointer)
            .and_then(|v| v.as_array())
            .unwrap_or_else(|| panic!("no enum at {pointer}"))
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect()
    }

    fn all_types() -> impl Iterator<Item = &'static DocumentType> {
        NORMATIVE_TYPES
            .iter()
            .chain(JUDICIAL_TYPES)
            .chain(ABBREVIATED_TYPES.iter().map(|(_, k)| k))
            .chain(std::iter::once(&BARE_ORDER))
    }

    #[test]
    fn spec_values_are_values_the_schema_accepts() {
        let types = schema_enum("/$defs/document_type/allOf/1/properties/value/enum");
        for k in all_types() {
            assert!(
                types.iter().any(|v| v == k.spec),
                "document_type {:?} of {:?}",
                k.spec,
                k.words
            );
        }
        let relations = schema_enum("/$defs/act/properties/relations/items/enum");
        for o in OPERATORS {
            assert!(
                relations.iter().any(|v| v == o.spec),
                "relation {:?} of {:?}",
                o.spec,
                o.words
            );
        }
    }

    #[test]
    fn every_operator_names_a_platform_relation_type() {
        for o in OPERATORS {
            assert!(
                PLATFORM_RELATION_TYPES.contains(&o.relation_type),
                "{:?} has Relation Type {:?}, which the platform does not hold",
                o.words,
                o.relation_type
            );
        }
    }

    #[test]
    fn no_kind_is_longer_than_the_reader_looks() {
        let longest = all_types().map(|k| k.words.len()).max().unwrap();
        assert!(
            longest <= 7,
            "raise MAX_TYPE_WORDS in reading/document_type.rs to {longest}"
        );
    }

    #[test]
    fn jurisdictions_are_folded_and_unique() {
        let mut keys = std::collections::HashSet::new();
        for j in PLATFORM_JURISDICTIONS {
            assert!(keys.insert(j.key), "{} is listed twice", j.key);
            assert!(!j.words.is_empty(), "{} has no words", j.key);
            assert!(
                j.words.iter().all(|w| w
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())),
                "{} is not folded",
                j.key
            );
        }
        assert_eq!(PLATFORM_JURISDICTIONS.len(), 377);
    }

    #[test]
    fn aliases_name_jurisdictions_the_platform_holds() {
        for (words, key) in JURISDICTION_ALIASES {
            assert!(
                Jurisdiction::by_key(key).is_some(),
                "{words:?} names {key}, which is not held"
            );
        }
    }

    #[test]
    fn entries_are_folded_and_unique() {
        let folded = |w: &str| {
            w.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-.' ".contains(c))
        };
        let lists: Vec<(&str, Vec<String>)> = vec![
            (
                "NORMATIVE_TYPES",
                NORMATIVE_TYPES.iter().map(|k| k.words.join(" ")).collect(),
            ),
            (
                "JUDICIAL_TYPES",
                JUDICIAL_TYPES.iter().map(|k| k.words.join(" ")).collect(),
            ),
            (
                "OPERATORS",
                OPERATORS.iter().map(|o| o.words.join(" ")).collect(),
            ),
            (
                "INTRODUCERS",
                INTRODUCERS.iter().map(|w| w.to_string()).collect(),
            ),
            (
                "SCOPE_WORDS",
                SCOPE_WORDS.iter().map(|w| w.to_string()).collect(),
            ),
            (
                "JURISDICTION_OPENINGS",
                JURISDICTION_OPENINGS
                    .iter()
                    .map(|w| w.to_string())
                    .collect(),
            ),
        ];
        for (name, entries) in lists {
            let mut seen = std::collections::HashSet::new();
            for e in &entries {
                assert!(
                    folded(e),
                    "{name}: {e:?} is not folded (lower case, no accents)"
                );
                assert!(seen.insert(e.clone()), "{name}: {e:?} is listed twice");
            }
        }
    }
}
