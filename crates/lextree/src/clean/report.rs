//! What a cleanup did to one text: how many edits each rule made, a few samples of them, and the flags it raised.
//!
//! The [`Recorder`] belongs to one run. Counts are exact; samples are capped at five per rule and cut to 80 columns, so
//! a text with a hundred thousand edits costs no more memory than one with ten. Samples hold legal wording, so they are
//! shown to authorized reviewers and never logged. The report has the shape of the platform's `CleanupReport::toArray`:
//! counts by rule code for the rules that fired, then the samples, grouped by rule in the order each rule first kept one.

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use super::php;
use super::rule::{Rule, RuleClass, RuleCounts};

const SAMPLES_PER_RULE: usize = 5;

const SAMPLE_WIDTH: usize = 80;

/// One example of an edit: a short piece of the text before the rule and the same piece after it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sample {
    pub rule: Rule,
    pub before: String,
    pub after: String,
}

/// Collects the edits of one cleanup run.
#[derive(Debug, Default)]
pub struct Recorder {
    counts: RuleCounts,
    /// The samples of each rule, the rules in the order they first kept a sample.
    samples: Vec<(Rule, Vec<Sample>)>,
}

impl Recorder {
    /// Counts edits that keep no sample.
    pub fn count(&mut self, rule: Rule, edits: u64) {
        if edits > 0 {
            self.counts.add(rule, edits);
        }
    }

    /// Counts one edit and keeps it as a sample while the rule has room for more.
    pub fn edit(&mut self, rule: Rule, before: &str, after: &str) {
        self.count(rule, 1);
        let slot = match self.samples.iter().position(|(r, _)| *r == rule) {
            Some(i) => i,
            None => {
                self.samples.push((rule, Vec::new()));
                self.samples.len() - 1
            }
        };
        let kept = &mut self.samples[slot].1;
        if kept.len() < SAMPLES_PER_RULE {
            kept.push(Sample {
                rule,
                before: php::strimwidth(before, SAMPLE_WIDTH, "…"),
                after: php::strimwidth(after, SAMPLE_WIDTH, "…"),
            });
        }
    }

    pub fn build(self) -> Report {
        Report {
            counts: self.counts,
            samples: self.samples.into_iter().flat_map(|(_, s)| s).collect(),
        }
    }
}

/// The review summary of a Working Text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    #[serde(serialize_with = "counts_by_code")]
    counts: RuleCounts,
    pub samples: Vec<Sample>,
}

impl Report {
    pub fn count(&self, rule: Rule) -> u64 {
        self.counts.get(rule)
    }

    /// The edits that changed the text, which excludes the flags.
    pub fn edits(&self) -> u64 {
        self.total(|class| class != RuleClass::Advice)
    }

    /// The occurrences the advice rules flagged without changing anything.
    pub fn flags(&self) -> u64 {
        self.total(|class| class == RuleClass::Advice)
    }

    /// The rules that fired with their counts, in the order of the catalogue.
    pub fn counts(&self) -> Vec<(Rule, u64)> {
        Rule::ALL
            .iter()
            .map(|&r| (r, self.count(r)))
            .filter(|(_, n)| *n > 0)
            .collect()
    }

    fn total(&self, keep: impl Fn(RuleClass) -> bool) -> u64 {
        Rule::ALL
            .iter()
            .filter(|r| keep(r.class()))
            .map(|&r| self.count(r))
            .sum()
    }
}

fn counts_by_code<S: Serializer>(counts: &RuleCounts, s: S) -> Result<S::Ok, S::Error> {
    let fired: Vec<_> = Rule::ALL.iter().filter(|&&r| counts.get(r) > 0).collect();
    let mut map = s.serialize_map(Some(fired.len()))?;
    for rule in fired {
        map.serialize_entry(rule.code(), &counts.get(*rule))?;
    }
    map.end()
}
