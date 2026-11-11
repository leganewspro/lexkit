//! Parser, normaliser and citation detector for DRC legal act titles.
//!
//! Three operations, one vocabulary:
//!
//! - [`parse_title`] reads a title into a record of Annotation Specification v1
//!   (document type, primary and related acts, references, dates, subject,
//!   parties, flags, identity sufficiency), every value with its `[start, end)`
//!   offset in code points;
//! - [`normalize`] reduces a record to what identifies its act: a family-specific
//!   key, the platform's Identified Work fingerprint and a canonical title;
//! - [`scan`] finds the acts a free text cites and what it says about them, and
//!   [`WorkIndex`] tells which known Work each citation names.
//!
//! ```
//! use legal_titles::{normalize, parse_title, Options};
//! let rec = parse_title("Loi n° 26/017 du 30 juin 2026 modifiant la loi n°17/001 du 08 février 2017", &Options::default());
//! assert_eq!(rec.acts[0].references[0].canonical.as_deref(), Some("26/017"));
//! assert_eq!(rec.acts[1].spec_relations(), vec!["amends"]);
//! assert_eq!(normalize(&rec).fingerprint.as_deref(), Some("26/017|2026-06-30"));
//! ```

pub mod acts;
pub mod citation;
pub mod date;
pub mod identity;
pub mod index;
pub mod judicial;
pub mod lexicon;
pub mod model;
pub mod reference;
pub mod relation_phrase;
pub mod text;
pub mod title;

pub use citation::{scan, Citation, Statement};
pub use identity::{normalize, Normalized};
pub use index::{Resolution, WorkIndex};
pub use title::{parse_title, Options};

/// Version of the annotation specification this crate emits.
pub const SPEC_VERSION: &str = "1.0.0";
