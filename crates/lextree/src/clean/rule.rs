//! The closed catalogue of changes the cleanup may make, with the class of each one.
//!
//! The rules are named by letter: A for characters, B for whitespace and lines, C for
//! Markdown and HTML, D for page chrome. A rule outside this catalogue cannot touch a text, and the report counts every
//! edit under one of these rules, so a reviewer can tell what happened to a source without reading a diff. The codes
//! are stable keys stored with a Working Text, and the variants are declared in their natural order (`B4` before `B4a`,
//! `C9` before `C10`), the order the report writes them in.

use serde::Serialize;

/// One rule of the catalogue. Its code is what the report writes and a caller stores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rule {
    ControlCharacters,
    Normalization,
    InvisibleCharacters,
    Entities,
    SpaceSeparators,
    UnreadableCharacter,
    LineBreaks,
    Tabs,
    EdgeSpaces,
    SpaceRuns,
    WideGap,
    BlankLines,
    WrappedLines,
    HeadingCut,
    Escapes,
    Headings,
    Quotes,
    Rules,
    RuleRuns,
    Lists,
    Tables,
    TableRemnant,
    Emphasis,
    Html,
    Links,
    Images,
    PageChrome,
    SourceLine,
    PageFurniture,
}

/// How far a rule may go. Layout and notation keep every word; a repair changes a character, an exclusion removes
/// text, and advice changes nothing and raises a flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleClass {
    Layout,
    Notation,
    Repair,
    Exclusion,
    Advice,
}

impl Rule {
    /// Every rule, in the order of the catalogue.
    pub const ALL: [Rule; 29] = [
        Rule::ControlCharacters,
        Rule::Normalization,
        Rule::InvisibleCharacters,
        Rule::Entities,
        Rule::SpaceSeparators,
        Rule::UnreadableCharacter,
        Rule::LineBreaks,
        Rule::Tabs,
        Rule::EdgeSpaces,
        Rule::SpaceRuns,
        Rule::WideGap,
        Rule::BlankLines,
        Rule::WrappedLines,
        Rule::HeadingCut,
        Rule::Escapes,
        Rule::Headings,
        Rule::Quotes,
        Rule::Rules,
        Rule::RuleRuns,
        Rule::Lists,
        Rule::Tables,
        Rule::TableRemnant,
        Rule::Emphasis,
        Rule::Html,
        Rule::Links,
        Rule::Images,
        Rule::PageChrome,
        Rule::SourceLine,
        Rule::PageFurniture,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Rule::ControlCharacters => "A1",
            Rule::Normalization => "A2",
            Rule::InvisibleCharacters => "A3",
            Rule::Entities => "A4",
            Rule::SpaceSeparators => "A5",
            Rule::UnreadableCharacter => "A6",
            Rule::LineBreaks => "B1",
            Rule::Tabs => "B2",
            Rule::EdgeSpaces => "B3",
            Rule::SpaceRuns => "B4",
            Rule::WideGap => "B4a",
            Rule::BlankLines => "B5",
            Rule::WrappedLines => "B6",
            Rule::HeadingCut => "C0",
            Rule::Escapes => "C1",
            Rule::Headings => "C2",
            Rule::Quotes => "C3",
            Rule::Rules => "C4",
            Rule::RuleRuns => "C4a",
            Rule::Lists => "C5",
            Rule::Tables => "C6",
            Rule::TableRemnant => "C6a",
            Rule::Emphasis => "C7",
            Rule::Html => "C8",
            Rule::Links => "C9",
            Rule::Images => "C10",
            Rule::PageChrome => "D1",
            Rule::SourceLine => "D2",
            Rule::PageFurniture => "D3",
        }
    }

    pub fn class(self) -> RuleClass {
        match self {
            Rule::ControlCharacters
            | Rule::Normalization
            | Rule::InvisibleCharacters
            | Rule::Entities => RuleClass::Repair,
            Rule::SpaceSeparators
            | Rule::LineBreaks
            | Rule::Tabs
            | Rule::EdgeSpaces
            | Rule::SpaceRuns
            | Rule::BlankLines
            | Rule::WrappedLines
            | Rule::HeadingCut => RuleClass::Layout,
            Rule::Escapes
            | Rule::Headings
            | Rule::Quotes
            | Rule::Lists
            | Rule::Tables
            | Rule::Emphasis
            | Rule::Html
            | Rule::Links => RuleClass::Notation,
            Rule::Rules
            | Rule::RuleRuns
            | Rule::Images
            | Rule::PageChrome
            | Rule::PageFurniture => RuleClass::Exclusion,
            Rule::UnreadableCharacter | Rule::WideGap | Rule::TableRemnant | Rule::SourceLine => {
                RuleClass::Advice
            }
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Rule::ControlCharacters => "Control characters removed",
            Rule::Normalization => "Combining characters normalized to NFC",
            Rule::InvisibleCharacters => "Soft hyphens and zero-width characters resolved",
            Rule::Entities => "HTML entities decoded",
            Rule::SpaceSeparators => "Unusual space separators turned into spaces",
            Rule::UnreadableCharacter => "Replacement character kept and flagged",
            Rule::LineBreaks => "Line breaks unified",
            Rule::Tabs => "Tabs turned into spaces",
            Rule::EdgeSpaces => "Spaces at the start and end of a line removed",
            Rule::SpaceRuns => "Runs of spaces collapsed",
            Rule::WideGap => "Wide gap between words flagged",
            Rule::BlankLines => "Stacks of blank lines collapsed",
            Rule::WrappedLines => "Lines wrapped inside a sentence joined",
            Rule::HeadingCut => "Line cut before a glued bold heading",
            Rule::Escapes => "Backslash escapes removed",
            Rule::Headings => "Heading marks removed",
            Rule::Quotes => "Quote marks removed",
            Rule::Rules => "Horizontal rules removed",
            Rule::RuleRuns => "Runs of hyphens inside a line turned into a line break",
            Rule::Lists => "List lines written in the canonical form",
            Rule::Tables => "Tables written in the canonical form",
            Rule::TableRemnant => "Pipe line that is no table flagged",
            Rule::Emphasis => "Emphasis and code markers removed",
            Rule::Html => "HTML tags removed",
            Rule::Links => "Links reduced to their label",
            Rule::Images => "Images removed",
            Rule::PageChrome => "Page chrome removed",
            Rule::SourceLine => "Source line kept and flagged",
            Rule::PageFurniture => "Running headers, footers and page numbers removed",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

impl Serialize for Rule {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.code())
    }
}

/// A count per rule, indexed by the rule's place in the catalogue.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RuleCounts([u64; 29]);

impl RuleCounts {
    pub(crate) fn add(&mut self, rule: Rule, edits: u64) {
        self.0[rule.index()] += edits;
    }

    pub(crate) fn get(&self, rule: Rule) -> u64 {
        self.0[rule.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_is_listed_once_in_its_place() {
        for (i, rule) in Rule::ALL.iter().enumerate() {
            assert_eq!(rule.index(), i, "{}", rule.code());
        }
    }

    #[test]
    fn the_catalogue_is_in_natural_order() {
        let codes: Vec<_> = Rule::ALL.iter().map(|r| r.code()).collect();
        assert_eq!(&codes[9..12], ["B4", "B4a", "B5"]);
        assert_eq!(&codes[9..13], ["B4", "B4a", "B5", "B6"]);
        assert_eq!(&codes[23..26], ["C8", "C9", "C10"]);
    }
}
