//! Reading the items to process: lines, CSV rows or JSONL objects.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::PathBuf;

use clap::{Args, ValueEnum};
use serde::Deserialize;

use lexcite::record::Origin;
use lexcite::Options;

use crate::{Context, Result};

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum Format {
    /// One title per line.
    Lines,
    /// A CSV file with a header row.
    Csv,
    /// One JSON object per line: `{"id", "title" or "text", "jurisdiction", "kind", "date"}`.
    Jsonl,
}

#[derive(Args)]
pub struct Input {
    /// Input file; standard input when absent.
    #[arg(long, short)]
    pub input: Option<PathBuf>,
    /// Input format. Defaults to `csv` for a `.csv` file, `jsonl` for `.jsonl`, `lines` otherwise.
    #[arg(long, short)]
    pub format: Option<Format>,
    /// CSV column holding the title.
    #[arg(long, default_value = "title")]
    pub title_col: String,
    /// CSV column holding a stable id, copied to the output.
    #[arg(long, default_value = "id")]
    pub id_col: String,
    /// CSV column holding the corpus date (audit only, never used to fill a field).
    #[arg(long, default_value = "date")]
    pub date_col: String,
    /// CSV column holding the Jurisdiction the corpus files the Work under.
    #[arg(long, default_value = "jurisdiction")]
    pub jurisdiction_col: String,
    /// CSV column holding the platform Work Kind (`case-law`, `normative-act`).
    #[arg(long, default_value = "kind")]
    pub kind_col: String,
    /// Dataset name recorded in `source.dataset`.
    #[arg(long)]
    pub dataset: Option<String>,
    /// Stop after this many items.
    #[arg(long)]
    pub limit: Option<usize>,
}

/// One title or text to process, with what the corpus knows about it.
#[derive(Default, Deserialize)]
pub struct Item {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, alias = "text")]
    pub title: String,
    /// The Jurisdiction the corpus files the Work under (`court` is accepted too).
    #[serde(default, alias = "court")]
    pub jurisdiction: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(skip)]
    pub row: u64,
}

pub fn iso_day(s: &str) -> Option<String> {
    let s = s.trim();
    let ok = s.len() == 10
        && s.char_indices().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        });
    ok.then(|| s.to_string())
}

impl Input {
    /// The input format: as given, or from the file extension.
    fn format(&self) -> Format {
        self.format.unwrap_or_else(|| {
            match self
                .input
                .as_ref()
                .and_then(|p| p.extension())
                .and_then(|e| e.to_str())
            {
                Some("csv") => Format::Csv,
                Some("jsonl") | Some("ndjson") => Format::Jsonl,
                _ => Format::Lines,
            }
        })
    }

    /// The dataset name recorded in `source.dataset`.
    pub fn dataset(&self) -> String {
        self.dataset.clone().unwrap_or_else(|| "stdin".into())
    }

    fn open(&self) -> io::Result<Box<dyn Read>> {
        Ok(match &self.input {
            Some(p) => Box::new(File::open(p)?),
            None => Box::new(io::stdin().lock()),
        })
    }
}

/// The items to process, and the origin their records declare.
pub fn read_items(input: &Input) -> Result<(Vec<Item>, Origin)> {
    let reader = input.open().context("cannot read input")?;
    let (mut items, origin) = match input.format() {
        Format::Lines => (read_lines(reader)?, Origin::UserSupplied),
        Format::Jsonl => (read_jsonl(reader)?, Origin::UserSupplied),
        Format::Csv => (read_csv(reader, input)?, Origin::CorpusRow),
    };
    if let Some(n) = input.limit {
        items.truncate(n);
    }
    Ok((items, origin))
}

fn read_lines(reader: impl Read) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    for (i, line) in BufReader::new(reader).lines().enumerate() {
        let line = line?;
        if !line.trim().is_empty() {
            items.push(Item {
                title: line.trim().to_string(),
                row: i as u64 + 1,
                ..Item::default()
            });
        }
    }
    Ok(items)
}

fn read_jsonl(reader: impl Read) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    for (i, line) in BufReader::new(reader).lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let mut item: Item =
            serde_json::from_str(&line).with_context(|| format!("line {}", i + 1))?;
        item.row = i as u64 + 1;
        items.push(item);
    }
    Ok(items)
}

fn read_csv(reader: impl Read, input: &Input) -> Result<Vec<Item>> {
    let mut rdr = csv::Reader::from_reader(reader);
    let headers = rdr.headers()?.clone();
    let col = |name: &str| {
        headers
            .iter()
            .position(|h| h.trim().eq_ignore_ascii_case(name))
    };
    let Some(ti) = col(&input.title_col) else {
        return Err(format!("no column {:?}; header is {:?}", input.title_col, headers).into());
    };
    let (idc, dc, jc, kc) = (
        col(&input.id_col),
        col(&input.date_col),
        col(&input.jurisdiction_col),
        col(&input.kind_col),
    );
    let mut items = Vec::new();
    for (i, rec) in rdr.records().enumerate() {
        let rec = rec?;
        let get = |c: Option<usize>| {
            c.and_then(|c| rec.get(c))
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        let Some(title) = get(Some(ti)) else { continue };
        items.push(Item {
            id: get(idc),
            title,
            jurisdiction: get(jc),
            kind: get(kc),
            date: get(dc),
            row: i as u64 + 1,
        });
    }
    Ok(items)
}

fn record_id(item: &Item) -> String {
    match &item.id {
        Some(id)
            if id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') =>
        {
            id.clone()
        }
        _ => format!("r{:05}", item.row),
    }
}

pub fn options(item: &Item, origin: Origin, dataset: &str) -> Options {
    Options {
        record_id: record_id(item),
        dataset: dataset.to_string(),
        origin,
        row: Some(item.row),
        csv_date: item.date.as_deref().and_then(iso_day),
        jurisdiction: item.jurisdiction.clone(),
        work_kind: item.kind.clone(),
    }
}
