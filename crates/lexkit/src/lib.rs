//! What the lexkit tools share to read French legal text.
//!
//! lexcite reads titles and citations and lextree reads the structure and layout of a text. Both work on
//! [`text::Text`], which holds a text as code points with a folded copy of the same length, so a match found
//! on the folded copy is a span of the original and every offset is a code-point offset. This crate holds text
//! mechanics and French inflection ([`inflect`]) only: no annotation record, Work Type or unit kind, which belong to the tool that reads them.

pub mod inflect;
pub mod io;
pub mod text;
