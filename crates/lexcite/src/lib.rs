//! Parser, normaliser and citation detector for DRC legal act titles.
//!
//! Three operations, one vocabulary:
//!
//! - [`parse_title`] reads a title into a record of Annotation Specification v1
//!   (document type, primary and related acts, references, dates, subject,
//!   parties, flags, identity sufficiency), every value with its `[start, end)`
//!   offset in code points;
//! - [`normalize`] reduces a record to what identifies its act: a family-specific
//!   key, every key that designates it and a canonical title;
//! - [`scan`] finds the acts a free text cites and what it says about them, and
//!   [`WorkIndex`] tells which known Work each citation names.
//!
//! ```
//! use lexcite::{normalize, parse_title, Options};
//! let rec = parse_title("Loi n° 26/017 du 30 juin 2026 modifiant la loi n°17/001 du 08 février 2017", &Options::default());
//! assert_eq!(rec.acts[0].references[0].canonical.as_deref(), Some("26/017"));
//! assert_eq!(rec.acts[1].spec_relations(), vec!["amends"]);
//! assert_eq!(
//!     normalize(&rec).key.as_deref(),
//!     Some("legislation|loi|26/017|2026-06-30|CD")
//! );
//! ```

pub mod citation;
pub mod identity;
pub mod index;
pub mod lexicon;
pub mod reading;
pub mod record;
pub use lexkit::text;
pub mod title;

pub use citation::{scan, Citation, Statement};
pub use identity::{
    citation_keys, citation_loose_keys, identify, key_numbers, normalize, Identified, Normalized,
};
pub use index::{CitationResolution, WorkIndex};
pub use title::{parse_title, Options};

/// Version of the annotation specification this crate emits.
pub const SPEC_VERSION: &str = "1.2.0";

/// Version of the JSON lines that `normalize` and `cite` write, repeated in each line
/// as `schema_version`. It changes when a field is removed, renamed or given another
/// meaning; a field that is added does not change it. A reader refuses a version it
/// does not know.
pub const OUTPUT_SCHEMA_VERSION: u32 = 4;
