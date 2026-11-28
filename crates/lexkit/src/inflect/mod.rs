//! French inflection: the gender and number of adjectives and past
//! participles, and the plural and singular of nouns.
//!
//! The rules are deterministic. Each one is an ending, its regular change,
//! and the words that break it, checked from the most specific to the most
//! general, like the French rules of [Doctrine Inflector]. A word with two
//! accepted forms (`idéal` → `idéals` or `idéaux`, `ciel` → `ciels` or
//! `cieux`), or a compound whose parts the rules cannot tell apart
//! (`timbre-poste`), returns an [`Error`] naming the candidates. The caller
//! states the form it wants instead of receiving a guess.
//!
//! Words are given in lower case, with their accents: `adopte` reads as a
//! word ending in a mute `e`, not as `adopté`.
//!
//! ```
//! use lexkit::inflect::{adjective, noun_plural, noun_singular};
//! assert_eq!(adjective("public").unwrap().feminine_singular, "publique");
//! assert_eq!(noun_plural("journal").unwrap(), "journaux");
//! assert_eq!(noun_singular("travaux").unwrap(), "travail");
//! ```
//!
//! [Doctrine Inflector]: https://github.com/doctrine/inflector

mod adjective;
mod noun;

use std::fmt;

pub use adjective::{adjective, feminine, masculine_plural, Forms};
pub use noun::{noun_plural, noun_singular};

/// Why a word has no single inflected form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The input is not a lower-case French word.
    NotAWord(String),
    /// The word has several accepted forms; the caller chooses one.
    Ambiguous {
        word: String,
        candidates: Vec<String>,
    },
    /// A compound whose parts the rules cannot decide (`timbre-poste`).
    Compound(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotAWord(word) => write!(f, "{word:?} is not a lower-case French word"),
            Error::Ambiguous { word, candidates } => {
                write!(f, "{word:?} has several forms: {}", candidates.join(", "))
            }
            Error::Compound(word) => {
                write!(f, "{word:?} is a compound the rules cannot inflect")
            }
        }
    }
}

impl std::error::Error for Error {}

/// A lower-case word of letters, apostrophes and hyphens.
fn check(word: &str) -> Result<(), Error> {
    let valid = !word.is_empty()
        && !word.starts_with('-')
        && !word.ends_with('-')
        && word
            .chars()
            .all(|c| c.is_lowercase() || c == '-' || c == '\'' || c == '’');
    if valid {
        Ok(())
    } else {
        Err(Error::NotAWord(word.to_owned()))
    }
}

/// The value for `word` in a list of `(word, value)` pairs.
fn lookup<'a>(table: &[(&str, &'a str)], word: &str) -> Option<&'a str> {
    table.iter().find(|(w, _)| *w == word).map(|(_, v)| *v)
}

/// `word` with `ending` replaced by `replacement`.
fn replace_ending(word: &str, ending: &str, replacement: &str) -> String {
    format!("{}{replacement}", &word[..word.len() - ending.len()])
}

fn ambiguous(word: &str, candidates: &[&str]) -> Error {
    Error::Ambiguous {
        word: word.to_owned(),
        candidates: candidates.iter().map(|c| (*c).to_owned()).collect(),
    }
}
