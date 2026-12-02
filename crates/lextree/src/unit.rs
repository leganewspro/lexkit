//! The kinds of structural unit a French legal text is divided into.
//!
//! The keys and ranks match the platform's StructuralUnitType.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
    Paragraph,
    Alinea,
    Point,
    Annex,
    Body,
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
            "paragraphe" | "§" => Some(UnitKind::Paragraph),
            "alinéa" | "alinea" => Some(UnitKind::Alinea),
            "point" => Some(UnitKind::Point),
            "annexe" | "annexes" => Some(UnitKind::Annex),
            _ => None,
        }
    }

    /// Lower ranks can contain higher ranks.
    pub fn rank(self) -> i8 {
        match self {
            Self::Body => -1,
            Self::Annex => 0,
            Self::Book => 1,
            Self::Part => 2,
            Self::Title => 3,
            Self::Chapter => 4,
            Self::Section => 5,
            Self::Subsection => 6,
            Self::Article => 7,
            Self::Preamble | Self::Paragraph => 8,
            Self::Alinea => 9,
            Self::Point => 10,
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
