//! Recognition of French document type phrases and their taxonomy keys.

pub(super) mod patterns;
mod tokens;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Error;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::vocabulary::{invalid, is_taxonomy_key, Bundle, Vocabulary};
use crate::reading::reference::{prefix_with_vocabulary, read_reference};
use crate::text::Text;
use tokens::{Token, Tokens};

/// The category of the document being named.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Normatif,
    Judiciaire,
}

/// A legal category in the shared catalogue.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CatalogueType {
    key: String,
    label: String,
    definition: String,
    category: Category,
    parent: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AliasEntry {
    type_key: Option<String>,
    forms: Vec<String>,
    context: Option<Category>,
    #[serde(default)]
    requires_reference: bool,
    #[serde(default)]
    annotations: Vec<serde::de::IgnoredAny>,
}

struct Alias {
    tokens: Vec<String>,
    type_key: String,
    context: Category,
    requires_reference: bool,
}

/// Validated catalogue and phrase lookup for one revision of the bundle.
pub struct Lexicon {
    types: BTreeMap<String, CatalogueType>,
    aliases: BTreeMap<String, Vec<Alias>>,
    revision: String,
    vocabulary: Vocabulary,
}

/// An exact source span and its possible types. Multiple keys record an ambiguous reading.
#[derive(Debug, Serialize)]
pub struct TypeMention<'a> {
    pub span: [usize; 2],
    pub raw: String,
    pub candidates: Vec<&'a str>,
}

impl Lexicon {
    /// Parse and validate a versioned TOML bundle.
    pub fn load(source: &str) -> Result<Self, Error> {
        let mut bundle: Bundle = toml::from_str(source).map_err(invalid)?;
        if bundle.schema_version != 1 {
            return Err(invalid(format!(
                "unsupported lexicon schema {}",
                bundle.schema_version
            )));
        }

        if bundle.types.is_empty() || bundle.aliases.is_empty() {
            return Err(invalid("the lexicon requires types and aliases"));
        }
        bundle.vocabulary.validate()?;
        let types = validate_types(bundle.types)?;
        let aliases = index_aliases(bundle.aliases, &types)?;
        let revision = format!("{:x}", Sha256::digest(source.as_bytes()));

        Ok(Self {
            types,
            aliases,
            revision,
            vocabulary: bundle.vocabulary,
        })
    }

    /// SHA-256 of the loaded bundle.
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// The immediate parent first, ending at the root.
    pub fn ancestors(&self, key: &str) -> Option<Vec<&str>> {
        let mut current = self.types.get(key)?;
        let mut ancestors = Vec::new();
        while let Some(parent) = current.parent.as_deref() {
            ancestors.push(parent);
            current = &self.types[parent];
        }
        Some(ancestors)
    }

    /// Read a type at the head of a title.
    pub fn title(&self, source: &str, context: Option<Category>) -> Option<TypeMention<'_>> {
        let text = Text::new(source);
        let head = text.skip_ws(0);
        let tokens = Tokens::new(&text);
        let mut cursor = tokens.iter().skip_while(|token| token.start < head);
        let first = cursor.next()?;
        let longest = self.aliases.get(&first.value)?.first()?.tokens.len();
        let opening: Vec<_> = std::iter::once(first).chain(cursor).take(longest).collect();
        self.mention_at(&text, &opening, context)
            .map(|(mention, _)| mention)
    }

    /// Find type phrases in prose, keeping the longest match at each position.
    pub fn mentions(&self, source: &str, context: Option<Category>) -> Vec<TypeMention<'_>> {
        let text = Text::new(source);
        let tokens: Vec<_> = Tokens::new(&text).iter().collect();
        let mut mentions = Vec::new();
        let mut position = 0;
        while position < tokens.len() {
            if let Some((mention, consumed)) = self.mention_at(&text, &tokens[position..], context)
            {
                mentions.push(mention);
                position += consumed;
            } else {
                position += 1;
            }
        }
        mentions
    }

    fn mention_at(
        &self,
        text: &Text,
        tokens: &[Token],
        context: Option<Category>,
    ) -> Option<(TypeMention<'_>, usize)> {
        let start = tokens.first()?;
        let aliases = self.aliases.get(&start.value)?;
        let valid = aliases.iter().filter(|alias| {
            tokens.len() >= alias.tokens.len()
                && tokens
                    .iter()
                    .zip(&alias.tokens)
                    .all(|(token, pattern)| &token.value == pattern)
                && (!alias.requires_reference
                    || has_reference(text, tokens[alias.tokens.len() - 1].end, &self.vocabulary))
        });
        let mut valid = valid.peekable();
        let longest = valid.peek()?.tokens.len();
        let end = tokens[longest - 1].end;
        let candidates = valid
            .take_while(|alias| alias.tokens.len() == longest)
            .filter(|alias| context.is_none_or(|value| value == alias.context))
            .map(|alias| alias.type_key.as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return None;
        }

        Some((
            TypeMention {
                span: [start.start, end],
                raw: text.slice(start.start, end),
                candidates,
            },
            longest,
        ))
    }
}

fn has_reference(text: &Text, end: usize, vocabulary: &Vocabulary) -> bool {
    prefix_with_vocabulary(text, text.skip_ws(end), vocabulary)
        .and_then(|after_prefix| read_reference(text, text.skip_ws(after_prefix)))
        .is_some_and(|(start, stop)| {
            text.chars[end..start]
                .iter()
                .all(|c| !tokens::is_line_break(*c))
                && text.chars[start..stop].iter().any(char::is_ascii_digit)
        })
}

fn validate_types(entries: Vec<CatalogueType>) -> Result<BTreeMap<String, CatalogueType>, Error> {
    let mut types = BTreeMap::new();
    for entry in entries {
        let key = entry.key.clone();
        if !is_taxonomy_key(&key)
            || entry.label.trim().is_empty()
            || entry.definition.trim().is_empty()
        {
            return Err(invalid(format!("invalid type {key:?}")));
        }
        if types.insert(key.clone(), entry).is_some() {
            return Err(invalid(format!("duplicate type {key:?}")));
        }
    }

    for entry in types.values() {
        let mut seen = BTreeSet::from([entry.key.as_str()]);
        let mut current = entry;
        while let Some(key) = current.parent.as_deref() {
            if !seen.insert(key) {
                return Err(invalid(format!("cyclic parent chain for {:?}", entry.key)));
            }
            let parent = types
                .get(key)
                .ok_or_else(|| invalid(format!("unknown parent {key:?} for {:?}", current.key)))?;
            if parent.category != current.category {
                return Err(invalid(format!(
                    "parent {key:?} has a different category from {:?}",
                    current.key
                )));
            }
            current = parent;
        }
    }
    Ok(types)
}

fn index_aliases(
    entries: Vec<AliasEntry>,
    types: &BTreeMap<String, CatalogueType>,
) -> Result<BTreeMap<String, Vec<Alias>>, Error> {
    let mut index: BTreeMap<String, Vec<Alias>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for entry in entries {
        if entry.forms.is_empty() {
            return Err(invalid(format!("no alias forms for {:?}", entry.type_key)));
        }
        let Some(type_key) = entry.type_key else {
            // The build uses annotation-only entries for schema 3 compatibility.
            if entry.annotations.is_empty() || entry.context.is_some() || entry.requires_reference {
                return Err(invalid("an alias without a type key needs an annotation"));
            }
            continue;
        };
        let work_type = types
            .get(&type_key)
            .ok_or_else(|| invalid(format!("alias refers to unknown type {type_key:?}")))?;
        let context = entry.context.unwrap_or(work_type.category);
        for form in entry.forms {
            let tokens: Vec<_> = Tokens::new(&Text::new(&form))
                .iter()
                .map(|token| token.value)
                .collect();
            let first = tokens
                .first()
                .filter(|token| token.starts_with(char::is_alphabetic))
                .ok_or_else(|| invalid(format!("invalid alias {form:?}")))?;
            if form.chars().any(tokens::is_line_break) || !seen.insert((context, tokens.clone())) {
                return Err(invalid(format!(
                    "multiline or duplicate alias {form:?} in {context:?}"
                )));
            }

            index.entry(first.clone()).or_default().push(Alias {
                tokens,
                type_key: type_key.clone(),
                context,
                requires_reference: entry.requires_reference,
            });
        }
    }
    for aliases in index.values_mut() {
        aliases.sort_by_key(|alias| std::cmp::Reverse(alias.tokens.len()));
    }
    Ok(index)
}
