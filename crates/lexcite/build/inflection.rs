//! French inflection for the word lists of `words.toml`, run by the build.
//!
//! A word list entry is a form, written as a string, or a lemma that stands
//! for its forms:
//!
//! - `{ verb = "porter", form = "present_participle" }` is `portant`.
//!   `{ verb = "adopter", form = "past_participle" }` is the past participle
//!   in its four gender and number forms (`adopté`, `adoptée`, `adoptés`,
//!   `adoptées`). `ablaut` conjugates the verb, irregular verbs included.
//! - `{ adjective = "relatif" }` is the four gender and number forms of an
//!   adjective given in the masculine singular.
//! - `{ noun = "article" }` is a noun and its plural.
//!
//! [`lexkit::inflect`] gives the gender and number forms, exceptions
//! included. A word it cannot decide (`idéal` has two plurals, `décret-loi`
//! is a compound) fails the build until the entry states the form:
//! `{ adjective = "idéal", plural = "idéaux" }`, `{ noun = "décret-loi",
//! plural = "décrets-lois" }`. A stated form also overrides the rules.
//! Lemmas keep their accents, and the readers fold the forms afterwards.
//!
//! The crate's tests include this file, so the rules are tested with the
//! parser.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Entry {
    Form(String),
    Verb(VerbEntry),
    Adjective(AdjectiveEntry),
    Noun(NounEntry),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerbEntry {
    pub verb: String,
    pub form: VerbForm,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerbForm {
    PresentParticiple,
    PastParticiple,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdjectiveEntry {
    pub adjective: String,
    pub feminine: Option<String>,
    pub plural: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NounEntry {
    pub noun: String,
    pub plural: Option<String>,
}

/// The forms an entry stands for, in order and without repeats.
pub fn forms(entry: &Entry) -> Result<Vec<String>, String> {
    let forms = match entry {
        Entry::Form(form) => vec![form.clone()],
        Entry::Verb(VerbEntry { verb, form }) => {
            let conjugated = ablaut::fra::Verb::from_infinitive(verb)
                .map_err(|e| format!("cannot conjugate {verb:?}: {e:?}"))?;
            match form {
                VerbForm::PresentParticiple => vec![conjugated.present_participle()],
                VerbForm::PastParticiple => {
                    let participle = conjugated.past_participle();
                    lexkit::inflect::adjective(&participle)
                        .map_err(|e| format!("{e}"))?
                        .distinct()
                        .into_iter()
                        .map(str::to_owned)
                        .collect()
                }
            }
        }
        Entry::Adjective(AdjectiveEntry {
            adjective,
            feminine,
            plural,
        }) => {
            let hint = |e: lexkit::inflect::Error| format!("{e}: state its `feminine` or `plural`");
            if feminine.is_none() && plural.is_none() {
                lexkit::inflect::adjective(adjective)
                    .map_err(hint)?
                    .distinct()
                    .into_iter()
                    .map(str::to_owned)
                    .collect()
            } else {
                let feminine = match feminine {
                    Some(f) => f.clone(),
                    None => lexkit::inflect::feminine(adjective).map_err(hint)?,
                };
                let plural = match plural {
                    Some(p) => p.clone(),
                    None => lexkit::inflect::masculine_plural(adjective).map_err(hint)?,
                };
                let feminine_plural = if feminine.ends_with(['s', 'x']) {
                    feminine.clone()
                } else {
                    format!("{feminine}s")
                };
                unique([adjective.clone(), feminine, plural, feminine_plural])
            }
        }
        Entry::Noun(NounEntry { noun, plural }) => {
            let plural = match plural {
                Some(p) => p.clone(),
                None => lexkit::inflect::noun_plural(noun)
                    .map_err(|e| format!("{e}: state its `plural`"))?,
            };
            unique([noun.clone(), plural])
        }
    };
    if forms.iter().any(|form| form.trim().is_empty()) {
        return Err(format!("{entry:?} has an empty form"));
    }
    Ok(forms)
}

fn unique<const N: usize>(forms: [String; N]) -> Vec<String> {
    let mut unique = Vec::new();
    for form in forms {
        if !unique.contains(&form) {
            unique.push(form);
        }
    }
    unique
}
