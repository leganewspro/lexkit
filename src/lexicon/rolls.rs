//! The rolls of a court: how a case number names the roll a decision is filed
//! on, and the Work Type the platform files it under.
//!
//! A spelled roll (« Rôle Constitutionnel 1699 », « Recours en Annulation 341 »)
//! is the name of a case-law Work Type, so it is read from `PLATFORM_WORK_TYPES`.
//! An abbreviated roll (`R.Const.`, `ROR`, `RP`) is not in the platform data:
//! this list mirrors the platform's `DocketRoles`.
//!
//! The short code is the canonical form of a roll: it is tied to the case
//! number (`RC1606`), so indexing and fingerprinting match on it, where
//! `Rôle Civil 1606` would not. A spelled roll is read as its code, never the
//! other way round.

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

/// The spelled Work Type a roll names (`Rôle Constitutionnel`), if it is one.
fn spelled_roll(roll: &str) -> Option<&'static str> {
    let words = folded_words(roll);
    PLATFORM_WORK_TYPES
        .iter()
        .filter(|t| t.kind == WorkKind::CaseLaw)
        .find(|t| folded_words(t.name) == words)
        .map(|t| t.key)
}

/// The capital letters of an abbreviated roll: dots and spaces dropped, a `0`
/// between letters read as `O`, accents dropped (`R0R` → `ROR`, `R.Rév` → `RREV`).
fn letters(roll: &str) -> String {
    let code: String = roll
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| match c {
            '0' => 'O',
            'é' | 'É' => 'E',
            c => c.to_ascii_uppercase(),
        })
        .collect();
    // `R. cont. 2320` is the constitutional roll, written with a short « cont ».
    if code == "RCONT" {
        "RCONST".to_string()
    } else {
        code
    }
}

/// Whether a roll is one the platform names: spelled, or one of the abbreviations of `ROLLS`.
pub fn is_known_roll(roll: &str) -> bool {
    spelled_roll(roll).is_some() || ROLLS.iter().any(|r| r.code == letters(roll))
}

/// Where the number of a case number starts: the first digit, except a `0`
/// between two letters (`R0R 585`), which is the letter O.
fn number_start(raw: &str) -> Option<usize> {
    let cs: Vec<(usize, char)> = raw.char_indices().collect();
    cs.iter().enumerate().find_map(|(i, &(at, c))| {
        let between_letters = i > 0
            && c == '0'
            && cs[i - 1].1.is_alphabetic()
            && cs.get(i + 1).is_some_and(|n| n.1.is_alphabetic());
        (c.is_ascii_digit() && !between_letters).then_some(at)
    })
}

/// The roll and the number of a case number written in any form (`R.Const. 1563`,
/// `RA 271/787-el`, `Rôle Pénal 839`).
pub fn split_case_number(raw: &str) -> Option<(&str, &str)> {
    let (roll, number) = raw.split_at(number_start(raw)?);
    let roll = roll.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '.' | '-' | '/'));
    (!roll.is_empty()).then_some((roll, number))
}

/// The short code of a roll: `RCONST` for `R.Const.`, `R.const` and
/// `Rôle Constitutionnel`; `ROR` for `R0R` and `Rôle des Ordonnances en Référé`.
pub fn roll_code(roll: &str) -> Option<String> {
    let code = match spelled_roll(roll) {
        Some(key) => ROLLS.iter().find(|r| r.work_type == key)?.code.to_string(),
        None => letters(roll),
    };
    (!code.is_empty()).then_some(code)
}

/// A case number with its roll in short form and no spaces: `RCONST1563`,
/// `RC1606`, `RA271/787-EL`; rolls chained with a slash stay chained
/// (`RP839/RP4719`). It is `None` when the text has no roll and number.
pub fn canonical_case_number(raw: &str) -> Option<String> {
    case_number_with(raw, "/", false)
}

/// The same for a title: the roll, a space and the number, the chained rolls apart
/// (`RP 839 / RP 4719`, `RCONST 1563`), so the number is a word of its own for search.
pub fn display_case_number(raw: &str) -> Option<String> {
    case_number_with(raw, " / ", true)
}

fn case_number_with(raw: &str, joiner: &str, display: bool) -> Option<String> {
    let (roll, number) = split_case_number(raw)?;
    let code = roll_code(roll)?;
    let code = if display { format!("{code} ") } else { code };
    let compact = |s: &str| -> String {
        s.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_uppercase()
    };
    Some(match chained_roll(number) {
        Some((first, next)) => format!(
            "{code}{}{joiner}{}",
            compact(first),
            case_number_with(next, joiner, display)?
        ),
        None => format!("{code}{}", compact(number)),
    })
}

/// The number of a case number and the next roll chained after a slash
/// (`839 / Rôle Pénal 4719`), told from a number that has slashes (`291/333/TSR`)
/// by what follows the slash: a roll and a number.
fn chained_roll(number: &str) -> Option<(&str, &str)> {
    number.char_indices().find_map(|(i, c)| {
        let next = number[i + 1..].trim_start();
        let roll = split_case_number(next)?.0;
        (c == '/'
            && next.starts_with(char::is_alphabetic)
            && (spelled_roll(roll).is_some() || letters(roll).starts_with('R')))
        .then_some((&number[..i], next))
    })
}

/// The Work Type of the roll a case number opens with (`Rôle Constitutionnel`,
/// `R.Const.`, `ROR`), given the key of the Jurisdiction when it is known.
pub fn roll_work_type(roll: &str, jurisdiction: Option<&str>) -> Option<&'static str> {
    if let Some(key) = spelled_roll(roll) {
        return Some(key);
    }
    let code = letters(roll);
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
    fn a_roll_is_written_as_its_short_code_however_the_title_spells_it() {
        for raw in [
            "R.Const. 1563",
            "R.const.1563",
            "R const 1563",
            "RCONST 1563",
            "Rôle Constitutionnel 1563",
        ] {
            assert_eq!(
                canonical_case_number(raw).as_deref(),
                Some("RCONST1563"),
                "{raw}"
            );
        }
        assert_eq!(
            canonical_case_number("Rôle Civil 1606").as_deref(),
            Some("RC1606")
        );
        assert_eq!(
            canonical_case_number("R.C. 1606").as_deref(),
            Some("RC1606")
        );
        assert_eq!(canonical_case_number("R0R 585").as_deref(), Some("ROR585"));
        assert_eq!(
            canonical_case_number("RA 271/787-el").as_deref(),
            Some("RA271/787-EL")
        );
        assert_eq!(
            canonical_case_number("R.Rév/021").as_deref(),
            Some("RREV021")
        );
        assert_eq!(
            canonical_case_number("R.P.A. 2287").as_deref(),
            Some("RPA2287")
        );
        assert_eq!(canonical_case_number("1606"), None);
        assert_eq!(
            canonical_case_number("Rôle Pénal 839 / Rôle Pénal 4719").as_deref(),
            Some("RP839/RP4719")
        );
        assert_eq!(
            canonical_case_number("RP 839/RP 4719"),
            canonical_case_number("Rôle Pénal 839 / Rôle Pénal 4719")
        );
        assert_eq!(
            display_case_number("RP 839/RP 4719").as_deref(),
            Some("RP 839 / RP 4719")
        );
        assert_eq!(
            display_case_number("Rôle Constitutionnel 1563").as_deref(),
            Some("RCONST 1563")
        );
        assert_eq!(
            display_case_number("R. cont. 2320").as_deref(),
            Some("RCONST 2320")
        );
        assert_eq!(
            display_case_number("R.Rév/021").as_deref(),
            Some("RREV 021")
        );
        // A number with slashes is not a chain of rolls.
        assert_eq!(
            canonical_case_number("Rôle Constitutionnel 291/333/TSR").as_deref(),
            Some("RCONST291/333/TSR")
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
