use std::str::FromStr;

use serde::Deserialize;

/// The legal classification of a Work Type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorkKind {
    NormativeAct,
    CaseLaw,
}

impl FromStr for WorkKind {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "normative-act" => Ok(Self::NormativeAct),
            "case-law" => Ok(Self::CaseLaw),
            _ => Err("expected normative-act or case-law"),
        }
    }
}

/// One row of `data/lexicon/types.toml`. The embedded catalogue uses static strings.
/// A catalogue loaded from TOML owns its strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkType<Text = &'static str> {
    /// Stable French key, for example `arrete-ministeriel`.
    pub key: Text,
    /// French name as written in the catalogue.
    #[serde(rename = "label")]
    pub name: Text,
    pub definition: Text,
    pub kind: WorkKind,
    /// The parent Work Type key, when the catalogue has one.
    pub parent: Option<Text>,
}
