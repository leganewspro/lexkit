//! Cleans a text of any origin into a Working Text of paragraphs, lists and tables, and reports what it changed.
//!
//! The cleanup runs at native speed beside the structure reading that follows it. The steps run in a fixed order: page furniture, characters, HTML, glued
//! headings, hyphen runs, inline markup, blocks, whitespace, wrapped lines. Page furniture goes first, while the form
//! feeds still mark the pages. Entities are decoded before the Markdown is read, a bold heading is cut
//! from the text before its markers go, the inline markers go before the blocks are read so a bold-wrapped list item
//! is the list item it is, and the spacing is settled last.
//!
//! Every step is a pure function of the text: no state between calls, no provider, no file. The rules follow PHP's
//! string and regular expression semantics character for character (see `php`), and [`RULES_VERSION`] names the
//! catalogue, so the same source and version always give the same Working Text. A text that is only chrome gives an
//! empty Working Text, and the caller decides what that means.

mod block;
mod character;
mod emphasis;
mod entities;
mod heading_cut;
mod html;
mod inline;
mod list_runs;
mod pages;
pub(crate) mod php;
mod reflow;
mod report;
mod residue;
mod rule;
mod rule_run;
mod whitespace;

use fancy_regex::{Captures, Regex, RegexBuilder};
use std::borrow::Cow;

pub use report::{Recorder, Report, Sample};
pub use residue::residue;
pub use rule::{Rule, RuleClass};

/// The version of the rule catalogue. A caller stores it with the
/// Working Text it produced, so a later change of the rules is never mistaken for the cleanup that ran.
pub const RULES_VERSION: u32 = 2;

/// A Working Text and the report of the cleanup that produced it.
#[derive(Debug, Clone)]
pub struct Cleaned {
    pub text: String,
    pub report: Report,
}

/// What a caller knows about a source that the text alone does not tell.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Running headers and footers to remove, written as the lines read with `#` for any number. Detection finds
    /// most of them in a paginated text; these also reach text without page breaks.
    pub furniture: Vec<String>,
}

/// Cleans one text.
pub fn clean(text: &str) -> Cleaned {
    clean_with(text, &Options::default())
}

/// Cleans one text with what the caller knows about its source.
pub fn clean_with(text: &str, options: &Options) -> Cleaned {
    let mut recorder = Recorder::default();
    let mut text = pages::process(text, &options.furniture, &mut recorder);
    let steps: [fn(&str, &mut Recorder) -> String; 7] = [
        character::process,
        html::process,
        heading_cut::process,
        rule_run::process,
        inline::process,
        block::process,
        whitespace::process,
    ];
    for step in steps {
        text = step(&text, &mut recorder);
    }
    let joined = reflow::process(&text, &mut recorder);
    // A join can put a list item next to a list of another kind or a paragraph, which the block step separates with
    // a blank line. That step ran before the join, so it runs again on the joined text, and the text settles in one
    // cleanup. Its blank lines are layout it would have written anyway, so this pass counts nothing.
    if joined != text {
        let mut layout = Recorder::default();
        text = whitespace::process(&block::process(&joined, &mut layout), &mut layout);
    } else {
        text = joined;
    }
    Cleaned {
        text,
        report: recorder.build(),
    }
}

/// How far a pattern may backtrack before it gives up on a line and leaves it as it is, as PHP leaves a subject when
/// `preg_replace_callback` fails.
const BACKTRACK_LIMIT: usize = 10_000_000;

fn compile(pattern: &str) -> Regex {
    RegexBuilder::new(pattern)
        .backtrack_limit(BACKTRACK_LIMIT)
        .build()
        .unwrap_or_else(|e| panic!("cleanup pattern {pattern:?}: {e}"))
}

/// Declares a pattern compiled once, on first use.
macro_rules! pattern {
    ($name:ident, $source:expr) => {
        static $name: std::sync::LazyLock<fancy_regex::Regex> =
            std::sync::LazyLock::new(|| $crate::clean::compile_pattern($source));
    };
}
pub(crate) use pattern;

pub(crate) fn compile_pattern(source: &str) -> Regex {
    compile(source)
}

/// `preg_replace_callback`: every match replaced by what the callback returns, left to right. When the pattern fails
/// on the text, the text comes back unchanged.
pub(crate) fn replace<'t>(
    regex: &Regex,
    text: &'t str,
    mut f: impl FnMut(&Captures) -> String,
) -> Cow<'t, str> {
    let mut out = String::new();
    let mut last = 0;
    let mut matched = false;
    for caps in regex.captures_iter(text) {
        let Ok(caps) = caps else {
            return Cow::Borrowed(text);
        };
        let m = caps.get(0).expect("group 0");
        out.push_str(&text[last..m.start()]);
        out.push_str(&f(&caps));
        last = m.end();
        matched = true;
    }
    if !matched {
        return Cow::Borrowed(text);
    }
    out.push_str(&text[last..]);
    Cow::Owned(out)
}

/// `preg_match`: whether the pattern matches; a failure is no match.
pub(crate) fn is_match(regex: &Regex, text: &str) -> bool {
    regex.is_match(text).unwrap_or(false)
}

/// `preg_match` with groups; a failure is no match.
pub(crate) fn captures<'t>(regex: &Regex, text: &'t str) -> Option<Captures<'t>> {
    regex.captures(text).ok().flatten()
}

/// The text of a group, or `""` when it did not take part, as PHP gives it.
pub(crate) fn group<'t>(caps: &Captures<'t>, i: usize) -> &'t str {
    caps.get(i).map_or("", |m| m.as_str())
}

/// `sprintf('U+%04X', mb_ord($c))`.
pub(crate) fn code_point(c: &str) -> String {
    format!("U+{:04X}", c.chars().next().map_or(0, |c| c as u32))
}
