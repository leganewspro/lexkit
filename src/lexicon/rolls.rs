//! The rolls of a court: how a case number names the roll a decision is filed
//! on, and the Work Type the platform files it under.
//!
//! A spelled roll (« Rôle Constitutionnel 1699 », « Recours en Annulation 341 »)
//! is the name of a case-law Work Type, so it is read from `PLATFORM_WORK_TYPES`.
//! An abbreviated roll (`R.Const.`, `ROR`, `RP`) is not in the platform data:
//! this list mirrors the platform's `DocketRoles`.

use super::{WorkKind, PLATFORM_WORK_TYPES};
use crate::text::{tokens, Text};

/// A roll abbreviation: its capital letters (dots and spaces removed, `0` read
/// as `O`, `É` as `E`), the Work Type it files a decision under, and the one
/// Jurisdiction it belongs to when the same letters mean another roll elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roll {
    pub code: &'static str,
    pub work_type: &'static str,
    pub jurisdiction: Option<&'static str>,
}

const fn roll(code: &'static str, work_type: &'static str) -> Roll {
    Roll {
        code,
        work_type,
        jurisdiction: None,
    }
}

const fn roll_at(code: &'static str, work_type: &'static str, jurisdiction: &'static str) -> Roll {
    Roll {
        code,
        work_type,
        jurisdiction: Some(jurisdiction),
    }
}

/// The roll abbreviations the platform files decisions under.
pub const ROLLS: &[Roll] = &[
    roll("RCONST", "constitutional-roll"),
    roll("RC", "civil-roll"),
    roll("RP", "criminal-roll"),
    roll("RCR", "referendum-litigation-roll"),
    roll("ROR", "summary-orders-roll"),
    roll("RORA", "summary-orders-appeal-roll"),
    roll("RR", "review-roll"),
    roll("RREV", "review-roll"),
    roll("RITE", "interpretation-roll"),
    roll("RA", "administrative-roll"),
    // At the Conseil d'État, RA is the roll of the appeals for annulment.
    roll_at("RA", "annulment-appeal", "conseil-d-etat"),
    // RCA is a roll of the Cour constitutionnelle only.
    roll_at(
        "RCA",
        "attribution-conflicts-roll",
        "cour-constitutionnelle",
    ),
];

/// The Work Type of the roll a case number opens with (`Rôle Constitutionnel`,
/// `R.Const.`, `ROR`), given the key of the Jurisdiction when it is known.
pub fn roll_work_type(roll: &str, jurisdiction: Option<&str>) -> Option<&'static str> {
    let words = folded_words(roll);
    let spelled = PLATFORM_WORK_TYPES
        .iter()
        .filter(|t| t.kind == WorkKind::CaseLaw)
        .find(|t| folded_words(t.name) == words);
    if let Some(t) = spelled {
        return Some(t.key);
    }
    let code: String = roll
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| match c {
            '0' => 'O',
            'é' | 'É' => 'E',
            c => c.to_ascii_uppercase(),
        })
        .collect();
    let rolls = ROLLS.iter().filter(|r| r.code == code);
    let at = |r: &&Roll| r.jurisdiction.is_some() && r.jurisdiction == jurisdiction;
    rolls
        .clone()
        .find(at)
        .or_else(|| rolls.clone().find(|r| r.jurisdiction.is_none()))
        .map(|r| r.work_type)
}

fn folded_words(s: &str) -> Vec<String> {
    let t = Text::new(s);
    tokens(&t, 0, t.len())
        .into_iter()
        .filter(|w| w.chars().all(char::is_alphanumeric))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spelled_roll_is_the_name_of_a_work_type() {
        assert_eq!(
            roll_work_type("Rôle Constitutionnel", None),
            Some("constitutional-roll")
        );
        assert_eq!(
            roll_work_type("Rôle des Ordonnances en Référé", None),
            Some("summary-orders-roll")
        );
        assert_eq!(
            roll_work_type("Recours en Annulation", None),
            Some("annulment-appeal")
        );
        assert_eq!(roll_work_type("Rôle Commercial", None), None);
    }

    #[test]
    fn an_abbreviated_roll_reads_its_letters() {
        assert_eq!(
            roll_work_type("R.Const.", None),
            Some("constitutional-roll")
        );
        assert_eq!(roll_work_type("R0R", None), Some("summary-orders-roll"));
        assert_eq!(roll_work_type("R.P.", None), Some("criminal-roll"));
        assert_eq!(roll_work_type("RPA", None), None);
    }

    #[test]
    fn some_letters_name_another_roll_at_one_jurisdiction() {
        assert_eq!(roll_work_type("RA", None), Some("administrative-roll"));
        assert_eq!(
            roll_work_type("RA", Some("conseil-d-etat")),
            Some("annulment-appeal")
        );
        assert_eq!(roll_work_type("RCA", None), None);
        assert_eq!(
            roll_work_type("RCA", Some("cour-constitutionnelle")),
            Some("attribution-conflicts-roll")
        );
    }

    #[test]
    fn every_roll_names_a_case_law_work_type() {
        for r in ROLLS {
            let t = super::super::WorkType::by_key(r.work_type);
            assert_eq!(t.map(|t| t.kind), Some(WorkKind::CaseLaw), "{}", r.code);
        }
    }
}
