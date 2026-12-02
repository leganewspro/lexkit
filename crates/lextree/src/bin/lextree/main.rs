//! JSON Lines interface for cleaning, outlining and structuring legal texts.

use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use lexkit::io::{emit, read_jsonl, Context, Result};
use lextree::{structure, toc};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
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
    /// Propose a reviewable table of contents for each Working Text.
    Toc,
    /// Structure each Working Text using its reviewed table of contents.
    Apply,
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

#[derive(Deserialize)]
struct ApplyItem {
    #[serde(default)]
    id: serde_json::Value,
    text: String,
    toc: toc::Toc,
}

#[derive(Serialize)]
struct TocOutput {
    id: serde_json::Value,
    #[serde(flatten)]
    toc: toc::Toc,
}

#[derive(Serialize)]
struct ApplyOutput<'a> {
    id: serde_json::Value,
    schema_version: u32,
    body: structure::Unit<'a>,
}

fn run(cli: Cli) -> Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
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
        }
        Command::Toc => {
            for (_, item) in read_jsonl::<Item>(io::stdin().lock())? {
                emit(
                    &mut out,
                    &TocOutput {
                        id: item.id,
                        toc: toc::extract(&item.text),
                    },
                )?;
            }
        }
        Command::Apply => {
            for (line, item) in read_jsonl::<ApplyItem>(io::stdin().lock())? {
                let body = structure::apply(&item.text, &item.toc)
                    .with_context(|| format!("line {line}"))?;
                emit(
                    &mut out,
                    &ApplyOutput {
                        id: item.id,
                        schema_version: structure::SCHEMA_VERSION,
                        body,
                    },
                )?;
            }
        }
    }
    out.flush()?;
    Ok(())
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
