//! `lexcite`: parse, normalise and scan DRC legal titles from the command line.
//!
//! Every command reads items (one per line, a CSV column, or JSONL objects)
//! and writes one JSON object per line, so another program can pipe titles
//! through it. Run `lexcite <command> --help` for the options.

mod input;
mod stats;

use lexkit::io::{emit, Context, Result};

use std::fs::File;
use std::io::{self, BufRead, BufWriter, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde::Deserialize;
use serde_json::json;

use input::{options, read_items, Input};
use lexcite::lexicon::types::TypeCatalogue;
use lexcite::lexicon::WorkKind;
use lexcite::lexicon::DEFAULT_LEXICON;
use lexcite::{identify, normalize, parse_title, scan, Statement, WorkIndex};
use stats::Stats;

#[derive(Parser)]
#[command(
    name = "lexcite",
    version,
    about = "Parse, normalise and detect citations in DRC legal titles"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Read French type phrases using the pilot catalogue.
    Types {
        #[command(flatten)]
        input: Input,
        /// Filter by Work Kind (normative-act or case-law).
        #[arg(long)]
        context: Option<WorkKind>,
        /// Read all type phrases in the text, including those after its opening.
        #[arg(long)]
        mentions: bool,
    },
    /// Annotate titles as Annotation Specification v1 records.
    Parse {
        #[command(flatten)]
        input: Input,
        /// Print counts per family, sufficiency and flag to stderr.
        #[arg(long)]
        stats: bool,
    },
    /// Reduce titles to their identity key, every key that designates them and a canonical title.
    Normalize {
        #[command(flatten)]
        input: Input,
    },
    /// Write the identity of numbers typed by hand, such as an Identified Work.
    ///
    /// Reads one JSON object per line from standard input, `{"id": "1", "work_type": "loi",
    /// "numbers": ["11-002"], "date": "2011-01-20"}` (`work_type` and `date` may be null), and writes
    /// `{"id", "numbers", "key", "keys"}`: the numbers in the form a key writes them, in their order,
    /// each once, the key, and every key that designates the text. It is the one place that writes
    /// the keys of numbers that were typed.
    Identify,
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

/// One line of input for `identify`.
#[derive(Deserialize)]
struct IdentifyItem {
    id: String,
    work_type: Option<String>,
    numbers: Vec<String>,
    date: Option<String>,
}

fn run(cli: Cli) -> Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    match cli.command {
        Command::Types {
            input,
            context,
            mentions,
        } => {
            let catalogue =
                TypeCatalogue::load(DEFAULT_LEXICON).context("invalid bundled lexicon")?;
            let (items, _) = read_items(&input)?;
            for item in &items {
                let found: Vec<_> = if mentions {
                    catalogue.mentions(&item.title, context)
                } else {
                    catalogue.title(&item.title, context).into_iter().collect()
                };
                emit(
                    &mut out,
                    &json!({
                        "schema_version": 1,
                        "id": item.id,
                        "parser_version": env!("CARGO_PKG_VERSION"),
                        "lexicon_revision": catalogue.revision(),
                        "mentions": found,
                    }),
                )?;
            }
        }
        Command::Parse { input, stats } => {
            let (items, origin) = read_items(&input)?;
            let dataset = input.dataset();
            let mut s = Stats::default();
            for item in &items {
                let rec = parse_title(&item.title, &options(item, origin, &dataset));
                if stats {
                    s.add(&rec);
                }
                emit(&mut out, &rec)?;
            }
            if stats {
                s.print();
            }
        }
        Command::Normalize { input } => {
            let (items, origin) = read_items(&input)?;
            let dataset = input.dataset();
            for item in &items {
                let rec = parse_title(&item.title, &options(item, origin, &dataset));
                let mut v = serde_json::to_value(normalize(&rec))?;
                v["id"] = json!(item.id);
                v["title"] = json!(item.title);
                v["schema_version"] = json!(lexcite::OUTPUT_SCHEMA_VERSION);
                emit(&mut out, &v)?;
            }
        }
        Command::Identify => {
            for line in io::stdin().lock().lines() {
                let line = line?;
                if line.trim().is_empty() {
                    continue;
                }
                let item: IdentifyItem = serde_json::from_str(&line).with_context(|| {
                    "a line is not {\"id\", \"work_type\", \"numbers\", \"date\"}".to_string()
                })?;
                let found = identify(
                    item.work_type.as_deref(),
                    &item.numbers,
                    item.date.as_deref(),
                );
                emit(
                    &mut out,
                    &json!({
                        "schema_version": lexcite::OUTPUT_SCHEMA_VERSION,
                        "id": item.id,
                        "numbers": found.numbers,
                        "key": found.key,
                        "keys": found.keys,
                        "loose_keys": found.loose_keys,
                    }),
                )?;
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
                        File::open(&p).with_context(|| format!("cannot read {}", p.display()))?;
                    Some(WorkIndex::from_csv(f)?)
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
                    // A title is its Work; a text names its Work with `work_id`.
                    let source =
                        item.work_id
                            .as_deref()
                            .or(if title { item.id.as_deref() } else { None });
                    idx.resolve_all_from(&mut cites, source);
                }
                emit(
                    &mut out,
                    &json!({
                        "schema_version": lexcite::OUTPUT_SCHEMA_VERSION,
                        "id": item.id,
                        "text": item.title,
                        "citations": cites,
                    }),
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
            eprintln!("lexcite: {e}");
            ExitCode::FAILURE
        }
    }
}
