//! Counts printed by `parse --stats`.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use lexcite::record::Record;

#[derive(Default)]
pub struct Stats {
    pub family: BTreeMap<String, usize>,
    pub sufficiency: BTreeMap<String, usize>,
    pub flags: BTreeMap<&'static str, usize>,
    pub date_conflicts: usize,
    pub total: usize,
}

impl Stats {
    pub fn add(&mut self, rec: &Record) {
        let name = |v: Value| v.as_str().unwrap_or("?").to_string();
        self.total += 1;
        *self.family.entry(name(json!(rec.family))).or_default() += 1;
        *self
            .sufficiency
            .entry(name(json!(rec.identity.sufficiency)))
            .or_default() += 1;
        for f in &rec.flags {
            *self.flags.entry(f.as_str()).or_default() += 1;
        }
        let title_day = rec.primary().and_then(|a| a.day());
        if let (Some(c), Some(d)) = (rec.provenance.csv_date.as_deref(), title_day) {
            if c != d {
                self.date_conflicts += 1;
            }
        }
    }

    pub fn print(&self) {
        eprintln!("titles: {}", self.total);
        eprintln!("family: {:?}", self.family);
        eprintln!("sufficiency: {:?}", self.sufficiency);
        eprintln!("flags: {:?}", self.flags);
        eprintln!(
            "corpus date differs from title date: {}",
            self.date_conflicts
        );
    }
}
