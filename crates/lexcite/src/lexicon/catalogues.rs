//! The Work Types, Jurisdictions and Relation Types that Lexcite classifies with.
//!
//! The build generates these tables: Work Types from the French catalogue of
//! `data/lexicon/types.toml`, Jurisdictions and Relation Types from
//! `data/catalogues/`. Edit the TOML files, not this module.

use super::{Jurisdiction, JurisdictionBranch, WorkKind, WorkType};

include!(concat!(env!("OUT_DIR"), "/catalogues.rs"));
