//! Reading and writing JSON lines, the format every lexkit command speaks.
//!
//! A command reads one JSON object per line and writes one JSON object per line, so another program can pipe
//! texts through it and match each answer to its question by `id`. Each tool writes its own `schema_version` in
//! every line: the version changes when a field is removed, renamed or given another meaning, never when a field
//! is added, and a reader refuses a version it does not know.

use std::io::{BufRead, BufReader, Read, Write};

use serde::de::DeserializeOwned;
use serde::Serialize;

/// Errors of a command: any I/O or JSON error, with an optional context line.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Prefixes an error with what was being done (`cannot read input: …`).
pub trait Context<T> {
    fn context(self, what: &str) -> Result<T>;
    fn with_context(self, what: impl FnOnce() -> String) -> Result<T>;
}

impl<T, E: std::fmt::Display> Context<T> for std::result::Result<T, E> {
    fn context(self, what: &str) -> Result<T> {
        self.map_err(|e| format!("{what}: {e}").into())
    }

    fn with_context(self, what: impl FnOnce() -> String) -> Result<T> {
        self.map_err(|e| format!("{}: {e}", what()).into())
    }
}

/// Reads one JSON object per line, skipping blank lines. Each value comes with its line number, from 1.
pub fn read_jsonl<T: DeserializeOwned>(reader: impl Read) -> Result<Vec<(u64, T)>> {
    let mut values = Vec::new();
    for (i, line) in BufReader::new(reader).lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let value = serde_json::from_str(&line).with_context(|| format!("line {}", i + 1))?;
        values.push((i as u64 + 1, value));
    }
    Ok(values)
}

/// Writes one value as one line of JSON.
pub fn emit(out: &mut impl Write, value: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut *out, value)?;
    writeln!(out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Item {
        id: String,
    }

    #[test]
    fn reads_lines_and_skips_blank_ones() {
        let items: Vec<(u64, Item)> =
            read_jsonl("{\"id\":\"a\"}\n\n{\"id\":\"b\"}\n".as_bytes()).unwrap();
        let ids: Vec<_> = items.iter().map(|(row, i)| (*row, i.id.as_str())).collect();
        assert_eq!(ids, vec![(1, "a"), (3, "b")]);
    }

    #[test]
    fn names_the_line_of_a_bad_object() {
        let err = read_jsonl::<Item>("{\"id\":\"a\"}\n{\"id\":\n".as_bytes())
            .err()
            .unwrap();
        assert!(err.to_string().starts_with("line 2:"), "{err}");
    }
}
