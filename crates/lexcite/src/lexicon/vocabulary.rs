//! Configurable vocabulary used by the title and citation readers.

use std::collections::BTreeSet;
use std::io::{Error, ErrorKind};
use std::sync::OnceLock;

use serde::Deserialize;

use super::types::{AliasEntry, CatalogueType};
use super::{Jurisdiction, WorkKind, WorkType, RELATION_TYPES};
use crate::text::Text;

/// The bundled vocabulary as a single TOML document. The word lists come
/// from `words.toml` with their lemmas expanded by the build.
pub const DEFAULT_LEXICON: &str = concat!(
    include_str!("../../data/lexicon/bundle.toml"),
    include_str!("../../data/lexicon/types.toml"),
    include_str!("../../data/lexicon/aliases.toml"),
    include_str!(concat!(env!("OUT_DIR"), "/words.toml")),
    include_str!("../../data/lexicon/calendar.toml"),
    include_str!("../../data/lexicon/jurisdiction.toml"),
    include_str!("../../data/lexicon/reference_prefixes.toml"),
    include_str!("../../data/lexicon/party_markers.toml"),
    include_str!("../../data/lexicon/rolls.toml"),
    include_str!("../../data/lexicon/appeals.toml"),
    include_str!("../../data/lexicon/title_operators.toml"),
);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Bundle {
    pub(super) schema_version: u32,
    pub(super) types: Vec<CatalogueType>,
    pub(super) aliases: Vec<AliasEntry>,
    pub(super) vocabulary: Vocabulary,
}

pub(crate) fn active() -> &'static Vocabulary {
    static VOCABULARY: OnceLock<Vocabulary> = OnceLock::new();
    VOCABULARY.get_or_init(|| {
        let mut bundle: Bundle = toml::from_str(DEFAULT_LEXICON).expect("bundled lexicon syntax");
        bundle.vocabulary.validate().expect("bundled vocabulary");
        bundle.vocabulary
    })
}

/// The parser vocabulary. Every section is required: the TOML files are the
/// only source of these words, and Rust holds no fallback copy.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Vocabulary {
    pub(crate) words: Words,
    pub(crate) calendar: Calendar,
    pub(crate) jurisdiction: JurisdictionWords,
    pub(crate) title_operators: Vec<TitleOperator>,
    pub(crate) rolls: Vec<ProcedureEntry>,
    pub(crate) appeals: Vec<ProcedureEntry>,
    pub(crate) reference_prefixes: Vec<ReferencePrefix>,
    pub(crate) party_markers: Vec<PartyMarker>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    pub(crate) introducers: Vec<String>,
    pub(crate) determiners: Vec<String>,
    pub(crate) name_stops: Vec<String>,
    pub(crate) name_describers: Vec<String>,
    pub(crate) making: Vec<String>,
    pub(crate) common_noun_types: Vec<String>,
    pub(crate) scope: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Calendar {
    pub(crate) month_names: [String; 12],
    pub(crate) aliases: Vec<(String, u32)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct JurisdictionWords {
    pub(crate) openings: Vec<String>,
    pub(crate) aliases: Vec<(Vec<String>, String)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TitleOperator {
    pub(crate) words: Vec<String>,
    pub(crate) spec: String,
    pub(crate) relation_type: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProcedureEntry {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) codes: Vec<String>,
    /// The Work Type key that schema 3 output emits for this procedure.
    pub(crate) work_type: String,
    pub(crate) jurisdiction: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReferencePrefix {
    pub(crate) form: String,
    #[serde(default)]
    pub(crate) followed_by_digit: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PartyMarker {
    pub(crate) form: String,
    #[serde(default)]
    pub(crate) followed_by_space: bool,
}

pub(crate) fn relation_key(value: &str) -> Option<&'static str> {
    RELATION_TYPES.iter().copied().find(|r| *r == value)
}

impl Vocabulary {
    pub(crate) fn procedures(&self) -> impl Iterator<Item = &ProcedureEntry> + Clone {
        self.rolls.iter().chain(&self.appeals)
    }

    pub(super) fn validate(&mut self) -> Result<(), Error> {
        let words = &mut self.words;
        for (label, entries) in [
            ("introducers", &mut words.introducers),
            ("determiners", &mut words.determiners),
            ("name stops", &mut words.name_stops),
            ("name describers", &mut words.name_describers),
            ("making", &mut words.making),
            ("scope", &mut words.scope),
            ("jurisdiction openings", &mut self.jurisdiction.openings),
        ] {
            fold_unique(label, entries)?;
        }

        let mut common_nouns = BTreeSet::new();
        for key in &words.common_noun_types {
            if WorkType::by_key(key).is_none() || !common_nouns.insert(key) {
                return Err(invalid(format!("invalid common-noun type {key:?}")));
            }
        }

        let mut months = BTreeSet::new();
        for (name, number) in &mut self.calendar.aliases {
            *name = folded(name);
            if name.is_empty() || !(1..=12).contains(number) || !months.insert(name.clone()) {
                return Err(invalid(format!("invalid month alias {name:?}")));
            }
        }
        if self
            .calendar
            .month_names
            .iter()
            .any(|s| s.trim().is_empty())
        {
            return Err(invalid("missing calendar month label"));
        }

        let mut aliases = BTreeSet::new();
        for (forms, key) in &mut self.jurisdiction.aliases {
            for word in forms.iter_mut() {
                *word = folded(word);
            }
            if forms.is_empty()
                || forms
                    .iter()
                    .any(|word| !word.chars().all(char::is_alphanumeric) || word.is_empty())
                || !aliases.insert(forms.clone())
                || Jurisdiction::by_key(key).is_none()
            {
                return Err(invalid(format!("invalid jurisdiction alias for {key:?}")));
            }
        }

        {
            let mut seen = BTreeSet::new();
            for operator in &mut self.title_operators {
                for word in &mut operator.words {
                    *word = folded(word);
                }
                if operator.words.is_empty()
                    || operator
                        .words
                        .iter()
                        .any(|word| word.is_empty() || word.contains(char::is_whitespace))
                    || !seen.insert(operator.words.clone())
                    || !is_taxonomy_key(&operator.spec)
                    || relation_key(&operator.relation_type).is_none()
                {
                    return Err(invalid(format!(
                        "invalid title operator {:?}",
                        operator.words
                    )));
                }
            }
        }

        let mut procedure_keys = BTreeSet::new();
        let mut procedure_labels = BTreeSet::new();
        let mut procedure_codes = BTreeSet::new();
        for entry in self.procedures() {
            let label = folded(&entry.label);
            if !is_taxonomy_key(&entry.key)
                || !procedure_keys.insert(&entry.key)
                || label.is_empty()
                || !procedure_labels.insert(label)
                || entry.codes.is_empty()
                || WorkType::by_key(&entry.work_type).map(|t| t.kind) != Some(WorkKind::CaseLaw)
                || entry
                    .jurisdiction
                    .as_deref()
                    .is_some_and(|key| Jurisdiction::by_key(key).is_none())
                || entry.codes.iter().any(|code| {
                    code.is_empty()
                        || !code.bytes().all(|b| b.is_ascii_uppercase())
                        || !procedure_codes.insert((code, &entry.jurisdiction))
                })
            {
                return Err(invalid(format!("invalid procedure entry {:?}", entry.key)));
            }
        }

        validate_markers(
            "reference prefix",
            self.reference_prefixes.iter().map(|p| p.form.as_str()),
        )?;
        for marker in &mut self.party_markers {
            marker.form = folded(&marker.form);
        }
        validate_markers(
            "party marker",
            self.party_markers.iter().map(|p| p.form.as_str()),
        )?;
        Ok(())
    }
}

fn validate_markers<'a>(label: &str, forms: impl Iterator<Item = &'a str>) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    for form in forms {
        if !form.starts_with(char::is_alphabetic)
            || form.ends_with(char::is_whitespace)
            || form.chars().any(|c| c.is_whitespace() && c != ' ')
            || !seen.insert(form.to_ascii_lowercase())
        {
            return Err(invalid(format!("invalid {label} {form:?}")));
        }
    }
    Ok(())
}

fn folded(source: &str) -> String {
    let text = Text::new(source.trim());
    text.folded(0, text.len())
}

fn fold_unique(label: &str, entries: &mut [String]) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    for value in entries {
        *value = folded(value);
        if value.is_empty() || !seen.insert(value.clone()) {
            return Err(invalid(format!("invalid or duplicate {label} {value:?}")));
        }
    }
    Ok(())
}

pub(super) fn invalid(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::InvalidData, error.to_string())
}

pub(super) fn is_taxonomy_key(key: &str) -> bool {
    key.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && key.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}
