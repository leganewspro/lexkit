//! Scope words: the parts of a text an effect can be narrowed to.

/// Words that narrow an effect to a part of a text (« les articles 3 et 4 »).
///
/// The nouns name the part. The adverbs at the end modify the relation phrase
/// itself (« abrogé partiellement par »): `citation` reads them there, not as
/// a part, and « notamment » (« in particular ») never narrows an effect.
pub const SCOPE_WORDS: &[&str] = &[
    // Major structural subdivisions.
    "livre",
    "livres",
    "partie",
    "parties",
    "titre",
    "titres",
    "chapitre",
    "chapitres",
    "section",
    "sections",
    "sous-section",
    "sous-sections",
    "paragraphe",
    "paragraphes",
    "subdivision",
    "subdivisions",
    // Subdivisions of articles and textual components.
    "article",
    "articles",
    "art",
    "arts",
    "alinea",
    "alineas",
    "al",
    "als",
    "point",
    "points",
    "tiret",
    "tirets",
    "item",
    "items",
    "phrase",
    "phrases",
    "tableau",
    "tableaux",
    "annexe",
    "annexes",
    "intitule",
    "intitules",
    // Provisions, clauses and stipulations.
    "disposition",
    "dispositions",
    "clause",
    "clauses",
    "stipulation",
    "stipulations",
    // Adverbs that restrict the scope.
    "partiellement",
    "notamment",
    "uniquement",
    "exclusivement",
];

/// The adverbs of `SCOPE_WORDS`, which modify a phrase instead of naming a part.
pub fn is_scope_adverb(w: &str) -> bool {
    w.ends_with("ment") && SCOPE_WORDS.contains(&w)
}
