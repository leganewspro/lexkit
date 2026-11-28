//! The Work Types, Jurisdictions and Relation Types that Lexcite classifies with.
//!
//! The build generates these tables from `data/catalogues/`. Edit the TOML
//! files there, not this module.

use super::{Jurisdiction, JurisdictionBranch, WorkKind, WorkType};

include!(concat!(env!("OUT_DIR"), "/catalogues.rs"));
