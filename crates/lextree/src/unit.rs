//! The kinds of structural unit a French legal text is divided into.
//!
//! The values are the platform's `StructuralUnitType` values, so a unit lextree reads maps to a unit the platform
//! stores without translation. Only the kinds a heading keyword names are listed; the platform's paragraph, alinea,
//! point and body units come from layout, not from a keyword.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UnitKind {
    Preamble,
    Book,
    Part,
    Title,
    Chapter,
    Section,
    Subsection,
    Article,
    Annex,
}

impl UnitKind {
    /// The kind a heading keyword names, ignoring case and a trailing dot: « Chapitre », « ART. », « Préambule ».
    pub fn of_keyword(keyword: &str) -> Option<UnitKind> {
        match keyword.to_lowercase().trim_end_matches('.') {
            "préambule" | "preambule" => Some(UnitKind::Preamble),
            "livre" => Some(UnitKind::Book),
            "partie" => Some(UnitKind::Part),
            "titre" => Some(UnitKind::Title),
            "chapitre" => Some(UnitKind::Chapter),
            "section" => Some(UnitKind::Section),
            "sous-section" => Some(UnitKind::Subsection),
            "article" | "art" => Some(UnitKind::Article),
            "annexe" => Some(UnitKind::Annex),
            _ => None,
        }
    }

    /// Whether the kind groups other units: Livre, Partie, Titre, Chapitre, Section and Sous-section.
    pub fn is_division(self) -> bool {
        matches!(
            self,
            UnitKind::Book
                | UnitKind::Part
                | UnitKind::Title
                | UnitKind::Chapter
                | UnitKind::Section
                | UnitKind::Subsection
        )
    }
}
