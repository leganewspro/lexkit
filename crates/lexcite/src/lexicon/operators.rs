//! The platform's Relation Types. The title operators that name them live in
//! `data/lexicon/title_operators.toml`.

/// The Relation Types of the platform (`RelationType` in the Corpus domain).
/// Every operator, and every relation phrase of citation detection, names one.
pub const PLATFORM_RELATION_TYPES: &[&str] = &[
    "cites",
    "amends",
    "partially-amends",
    "repeals",
    "partially-repeals",
    "implements",
    "applies",
    "ratifies",
    "based-on",
    "interprets",
    "consolidates",
    "replaces",
];
