/// The rules for forming identity keys and assessing the evidence in a title.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityFamily {
    Legislation,
    Administrative,
    Judicial,
    Agreement,
    Unnumbered,
    Other,
    Unknown,
}
