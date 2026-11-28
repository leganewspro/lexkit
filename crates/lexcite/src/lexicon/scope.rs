//! Scope words: the parts of a text an effect can be narrowed to.
//!
//! The words live in `[vocabulary.words].scope` of `data/lexicon/words.toml`.
//! The nouns name the part. The adverbs modify the relation phrase itself
//! (« abrogé partiellement par »): `citation` reads them there, not as a part,
//! and « notamment » (« in particular ») never narrows an effect.

/// The adverbs among the scope words of `words.toml`, which modify a phrase instead of naming a part.
pub fn is_scope_adverb(w: &str) -> bool {
    w.ends_with("ment")
        && crate::lexicon::vocabulary::active()
            .words
            .scope
            .iter()
            .any(|entry| entry == w)
}
