use std::env;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

use lexkit::text::Text;
use serde::Deserialize;

const ALIASES: &str = "data/lexicon/aliases.toml";

#[derive(Deserialize)]
struct AliasTable {
    aliases: Vec<Alias>,
}

#[derive(Deserialize)]
struct Alias {
    forms: Vec<String>,
    #[serde(default)]
    annotations: Vec<Annotation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Annotation {
    value: String,
    work_type: String,
    family: Family,
    #[serde(default)]
    mode: Mode,
    #[serde(default)]
    allows_spaced_hyphen: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Family {
    Legislation,
    Administrative,
    Judicial,
    Agreement,
    Unnumbered,
    Other,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    #[default]
    Normative,
    Judicial,
    Abbreviation,
    BareOrder,
}

fn main() {
    println!("cargo:rerun-if-changed={ALIASES}");
    let source = fs::read_to_string(ALIASES).expect("read bundled document aliases");
    let table: AliasTable = toml::from_str(&source).expect("parse bundled document aliases");

    let mut normative = Vec::new();
    let mut judicial = Vec::new();
    let mut abbreviated = Vec::new();
    let mut compounds = Vec::new();
    let mut bare_order = None;
    for alias in table.aliases {
        assert!(!alias.forms.is_empty(), "an alias needs at least one form");
        for form in &alias.forms {
            let text = Text::new(form);
            for annotation in &alias.annotations {
                let words: Vec<_> = if matches!(annotation.mode, Mode::Abbreviation) {
                    Vec::new()
                } else {
                    let words = text.words_from(0, text.len());
                    assert!(
                        words.last().is_some_and(|word| word.end == text.len()),
                        "invalid annotation phrase {form:?}"
                    );
                    words.into_iter().map(|word| word.folded).collect()
                };
                let pattern = format!(
                    "kind(&{words:?}, {:?}, {:?}, Family::{:?})",
                    annotation.value, annotation.work_type, annotation.family
                );
                if annotation.allows_spaced_hyphen {
                    assert!(
                        matches!(annotation.mode, Mode::Normative) && words.len() == 2,
                        "a spaced hyphen requires two normative type words in {form:?}"
                    );
                    compounds.push(pattern.clone());
                }
                match annotation.mode {
                    Mode::Normative => normative.push(pattern),
                    Mode::Judicial => judicial.push(pattern),
                    Mode::Abbreviation => {
                        let folded = text.folded(0, text.len());
                        abbreviated.push(format!("({folded:?}, {pattern})"));
                    }
                    Mode::BareOrder => {
                        assert!(
                            bare_order.replace(pattern).is_none(),
                            "duplicate bare order"
                        );
                    }
                }
            }
        }
    }

    let mut output = String::new();
    for (name, item, entries) in [
        ("NORMATIVE_TYPES", "DocumentType", normative),
        ("JUDICIAL_TYPES", "DocumentType", judicial),
        ("ABBREVIATED_TYPES", "(&str, DocumentType)", abbreviated),
        ("COMPOUND_TYPES", "DocumentType", compounds),
    ] {
        writeln!(output, "pub const {name}: &[{item}] = &[").unwrap();
        for entry in entries {
            writeln!(output, "    {entry},").unwrap();
        }
        writeln!(output, "];\n").unwrap();
    }
    let bare_order = bare_order.expect("missing bare order pattern");
    writeln!(output, "pub const BARE_ORDER: DocumentType = {bare_order};").unwrap();

    let destination = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(destination.join("document_patterns.rs"), output).expect("write document patterns");
}
