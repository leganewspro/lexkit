//! lextree reads the layout and structure of French legal texts without a model.
//!
//! [`clean::clean`] turns a text of any origin into a Working Text of paragraphs, lists and tables, with a report of
//! every edit. [`heading`] finds where legal headings start. Structure reading builds on both.

pub mod clean;
pub mod heading;
pub mod unit;

/// Version of the JSON lines `lextree clean` writes, repeated in each line as `schema_version`.
pub const OUTPUT_SCHEMA_VERSION: u32 = 1;
