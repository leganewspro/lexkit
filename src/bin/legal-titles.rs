//! `legal-titles`: parse, normalise and scan DRC legal titles from the command line.
//!
//! Every command reads items (one per line, a CSV column, or JSONL objects)
//! and writes one JSON object per line, so another program can pipe titles
//! through it. Run `legal-titles <command> --help` for the options.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Deserialize;
use serde_json::{json, Value};

use legal_titles::model::{Origin, Record};
use legal_titles::{normalize, parse_title, scan, Options, Statement, WorkIndex};

#[derive(Parser)]
#[command(
    name = "legal-titles",
    version,
    about = "Parse, normalise and detect citations in DRC legal titles"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Annotate titles as Annotation Specification v1 records.
    Parse {
        #[command(flatten)]
        input: Input,
        /// Print counts per family, sufficiency and flag to stderr.
        #[arg(long)]
        stats: bool,
    },
    /// Reduce titles to their identity key, platform fingerprint and canonical title.
    Normalize {
        #[command(flatten)]
        input: Input,
    },
    /// Find the acts each text cites and the relation it states to them.
    Cite {
        #[command(flatten)]
        input: Input,
        /// The texts are titles: the act a title opens with is the text itself.
        #[arg(long)]
        title: bool,
        /// A works CSV (`id`, `title`, `type`, `kind`, `jurisdiction`) to resolve citations against.
        #[arg(long)]
        index: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
enum Format {
    /// One title per line.
    Lines,
    /// A CSV file with a header row.
    Csv,
    /// One JSON object per line: `{"id", "title" or "text", "court", "kind", "date"}`.
    Jsonl,
}

#[derive(Args)]
struct Input {
    /// Input file; standard input when absent.
    #[arg(long, short)]
    input: Option<PathBuf>,
    /// Input format. Defaults to `csv` for a `.csv` file, `jsonl` for `.jsonl`, `lines` otherwise.
    #[arg(long, short)]
    format: Option<Format>,
    /// CSV column holding the title.
    #[arg(long, default_value = "title")]
    title_col: String,
    /// CSV column holding a stable id, copied to the output.
    #[arg(long, default_value = "id")]
    id_col: String,
    /// CSV column holding the corpus date (audit only, never used to fill a field).
    #[arg(long, default_value = "date")]
    date_col: String,
    /// CSV column holding the court the corpus files the Work under.
    #[arg(long, default_value = "jurisdiction")]
    court_col: String,
    /// CSV column holding the platform Work Kind (`case-law`, `normative-act`).
    #[arg(long, default_value = "kind")]
    kind_col: String,
    /// Dataset name recorded in `source.dataset`.
    #[arg(long)]
    dataset: Option<String>,
    /// Stop after this many items.
    #[arg(long)]
    limit: Option<usize>,
}

/// One title or text to process, with what the corpus knows about it.
#[derive(Default, Deserialize)]
struct Item {
    #[serde(default)]
    id: Option<String>,
    #[serde(default, alias = "text")]
    title: String,
    #[serde(default)]
    court: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    date: Option<String>,
    #[serde(skip)]
    row: u64,
}

fn iso_day(s: &str) -> Option<String> {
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

fn open(path: &Option<PathBuf>) -> io::Result<Box<dyn Read>> {
    Ok(match path {
        Some(p) => Box::new(File::open(p)?),
        None => Box::new(io::stdin().lock()),
    })
}

fn read_items(input: &Input) -> Result<(Vec<Item>, Origin), String> {
    let format = input.format.unwrap_or_else(|| {
        match input
            .input
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
        {
            Some("csv") => Format::Csv,
            Some("jsonl") | Some("ndjson") => Format::Jsonl,
            _ => Format::Lines,
        }
    });
    let reader = open(&input.input).map_err(|e| format!("cannot read input: {e}"))?;
    let mut items = Vec::new();
    let origin = match format {
        Format::Lines => {
            for (i, line) in BufReader::new(reader).lines().enumerate() {
                let line = line.map_err(|e| e.to_string())?;
                if !line.trim().is_empty() {
                    items.push(Item {
                        title: line.trim().to_string(),
                        row: i as u64 + 1,
                        ..Item::default()
                    });
                }
            }
            Origin::UserSupplied
        }
        Format::Jsonl => {
            for (i, line) in BufReader::new(reader).lines().enumerate() {
                let line = line.map_err(|e| e.to_string())?;
                if line.trim().is_empty() {
                    continue;
                }
                let mut item: Item =
                    serde_json::from_str(&line).map_err(|e| format!("line {}: {e}", i + 1))?;
                item.row = i as u64 + 1;
                items.push(item);
            }
            Origin::UserSupplied
        }
        Format::Csv => {
            let mut rdr = csv::Reader::from_reader(reader);
            let headers = rdr.headers().map_err(|e| e.to_string())?.clone();
            let col = |name: &str| {
                headers
                    .iter()
                    .position(|h| h.trim().eq_ignore_ascii_case(name))
            };
            let ti = col(&input.title_col).ok_or_else(|| {
                format!("no column {:?}; header is {:?}", input.title_col, headers)
            })?;
            let (idc, dc, cc, kc) = (
                col(&input.id_col),
                col(&input.date_col),
                col(&input.court_col),
                col(&input.kind_col),
            );
            for (i, rec) in rdr.records().enumerate() {
                let rec = rec.map_err(|e| e.to_string())?;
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
                    court: get(cc),
                    kind: get(kc),
                    date: get(dc),
                    row: i as u64 + 1,
                });
            }
            Origin::CorpusRow
        }
    };
    if let Some(n) = input.limit {
        items.truncate(n);
    }
    Ok((items, origin))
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

fn options(item: &Item, origin: Origin, dataset: &str) -> Options {
    Options {
        record_id: record_id(item),
        dataset: dataset.to_string(),
        origin,
        row: Some(item.row),
        csv_date: item.date.as_deref().and_then(iso_day),
        court: item.court.clone(),
        work_kind: item.kind.clone(),
    }
}

#[derive(Default)]
struct Stats {
    family: BTreeMap<String, usize>,
    sufficiency: BTreeMap<String, usize>,
    flags: BTreeMap<&'static str, usize>,
    date_conflicts: usize,
    total: usize,
}

impl Stats {
    fn add(&mut self, rec: &Record) {
        let name = |v: Value| v.as_str().unwrap_or("?").to_string();
        self.total += 1;
        *self.family.entry(name(json!(rec.family))).or_default() += 1;
        *self
            .sufficiency
            .entry(name(json!(rec.identity.sufficiency)))
            .or_default() += 1;
        for f in &rec.flags {
            *self.flags.entry(f).or_default() += 1;
        }
        let title_day = rec.primary().and_then(|a| a.day());
        if let (Some(c), Some(d)) = (rec.source.csv_date.as_deref(), title_day) {
            if c != d {
                self.date_conflicts += 1;
            }
        }
    }

    fn print(&self) {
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

fn run(cli: Cli) -> Result<(), String> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut emit = |v: &dyn erased::Json| -> Result<(), String> {
        writeln!(out, "{}", v.line()).map_err(|e| e.to_string())
    };

    match cli.command {
        Command::Parse { input, stats } => {
            let (items, origin) = read_items(&input)?;
            let dataset = input.dataset.clone().unwrap_or_else(|| "stdin".into());
            let mut s = Stats::default();
            for item in &items {
                let rec = parse_title(&item.title, &options(item, origin, &dataset));
                if stats {
                    s.add(&rec);
                }
                emit(&rec)?;
            }
            if stats {
                s.print();
            }
        }
        Command::Normalize { input } => {
            let (items, origin) = read_items(&input)?;
            let dataset = input.dataset.clone().unwrap_or_else(|| "stdin".into());
            for item in &items {
                let rec = parse_title(&item.title, &options(item, origin, &dataset));
                let n = normalize(&rec);
                let mut v = serde_json::to_value(&n).map_err(|e| e.to_string())?;
                v["id"] = json!(item.id);
                v["title"] = json!(item.title);
                emit(&v)?;
            }
        }
        Command::Cite {
            input,
            title,
            index,
        } => {
            let (items, _) = read_items(&input)?;
            let index = match index {
                Some(p) => {
                    let f =
                        File::open(&p).map_err(|e| format!("cannot read {}: {e}", p.display()))?;
                    Some(WorkIndex::from_csv(f).map_err(|e| e.to_string())?)
                }
                None => None,
            };
            let statement = if title {
                Statement::Title
            } else {
                Statement::Text
            };
            for item in &items {
                let mut cites = scan(&item.title, statement);
                if let Some(idx) = &index {
                    idx.resolve_all(&mut cites);
                }
                emit(&json!({ "id": item.id, "text": item.title, "citations": cites }))?;
            }
        }
    }
    Ok(())
}

/// Serialising both records and plain values through one writer.
mod erased {
    pub trait Json {
        fn line(&self) -> String;
    }

    impl<T: serde::Serialize> Json for T {
        fn line(&self) -> String {
            serde_json::to_string(self)
                .unwrap_or_else(|e| format!("{{\"error\":{:?}}}", e.to_string()))
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("legal-titles: {e}");
            ExitCode::FAILURE
        }
    }
}
