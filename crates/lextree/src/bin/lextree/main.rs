//! `lextree`: clean legal texts into Working Texts from the command line.
//!
//! `lextree clean` reads JSON lines `{"id", "text", "furniture"?}` and writes
//! `{"schema_version", "rules_version", "id", "text",
//! "counts", "samples"}` per line, in the input order.

use std::io::{self, BufWriter};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use lexkit::io::{emit, read_jsonl, Result};
use rayon::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Parser)]
#[command(
    name = "lextree",
    version,
    about = "Clean and structure DRC legal texts"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Clean texts into Working Texts, reading JSON lines from standard input.
    Clean,
}

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    id: serde_json::Value,
    text: String,
    /// Running headers and footers to remove, with `#` for any number.
    #[serde(default)]
    furniture: Vec<String>,
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Clean => {
            let items: Vec<(u64, Item)> = read_jsonl(io::stdin().lock())?;
            let cleaned: Vec<_> = items
                .par_iter()
                .map(|(_, item)| {
                    lextree::clean::clean_with(
                        &item.text,
                        &lextree::clean::Options {
                            furniture: item.furniture.clone(),
                        },
                    )
                })
                .collect();
            let mut out = BufWriter::new(io::stdout().lock());
            for ((_, item), c) in items.iter().zip(cleaned) {
                let mut line = json!({
                    "schema_version": lextree::OUTPUT_SCHEMA_VERSION,
                    "rules_version": lextree::clean::RULES_VERSION,
                    "id": item.id,
                    "text": c.text,
                });
                let report = serde_json::to_value(&c.report)?;
                line["counts"] = report["counts"].clone();
                line["samples"] = report["samples"].clone();
                emit(&mut out, &line)?;
            }
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("lextree: {e}");
            ExitCode::FAILURE
        }
    }
}
