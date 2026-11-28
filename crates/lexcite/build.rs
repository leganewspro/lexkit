use std::collections::{HashMap, HashSet};
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

use lexkit::text::{fold_char, is_combining, Text};
use serde::Deserialize;

#[path = "build/inflection.rs"]
mod inflection;

const ALIASES: &str = "data/lexicon/aliases.toml";
const WORK_TYPES: &str = "data/lexicon/types.toml";
const JURISDICTIONS: &str = "data/catalogues/jurisdictions.toml";
const RELATION_TYPES: &str = "data/catalogues/relation_types.toml";
const WORDS: &str = "data/lexicon/words.toml";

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
    let destination = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(
        destination.join("document_patterns.rs"),
        document_patterns(),
    )
    .expect("write document patterns");
    fs::write(destination.join("catalogues.rs"), catalogues()).expect("write catalogues");
    fs::write(destination.join("words.toml"), words()).expect("write word lists");
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WordsFile {
    vocabulary: WordsSection,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WordsSection {
    words: WordLists,
}

/// The word lists of `words.toml`. Every list but `common_noun_types`, which
/// holds Work Type keys, may name lemmas.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WordLists {
    introducers: Vec<inflection::Entry>,
    determiners: Vec<inflection::Entry>,
    name_stops: Vec<inflection::Entry>,
    name_describers: Vec<inflection::Entry>,
    making: Vec<inflection::Entry>,
    common_noun_types: Vec<String>,
    scope: Vec<inflection::Entry>,
}

/// `words.toml` with every lemma expanded into its forms, as the bundle embeds it.
fn words() -> String {
    let file: WordsFile = read(WORDS);
    let lists = file.vocabulary.words;
    let mut output = String::from("\n[vocabulary.words]\n");
    for (name, entries) in [
        ("introducers", &lists.introducers),
        ("determiners", &lists.determiners),
        ("name_stops", &lists.name_stops),
        ("name_describers", &lists.name_describers),
        ("making", &lists.making),
        ("scope", &lists.scope),
    ] {
        let mut forms: Vec<String> = Vec::new();
        for entry in entries {
            let generated =
                inflection::forms(entry).unwrap_or_else(|e| panic!("{WORDS}: {name}: {e}"));
            for form in generated {
                if !forms.contains(&form) {
                    forms.push(form);
                }
            }
        }
        write_list(&mut output, name, &forms);
    }
    write_list(&mut output, "common_noun_types", &lists.common_noun_types);
    output
}

fn write_list(output: &mut String, name: &str, forms: &[String]) {
    let quoted: Vec<_> = forms.iter().map(|form| toml_string(form)).collect();
    writeln!(output, "{name} = [{}]", quoted.join(", ")).unwrap();
}

/// A TOML basic string.
fn toml_string(value: &str) -> String {
    let mut quoted = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            c if c.is_control() => write!(quoted, "\\u{:04X}", c as u32).unwrap(),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

fn document_patterns() -> String {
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
    output
}

/// The French catalogue of `types.toml`, the one list of Work Types.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkTypeTable {
    types: Vec<WorkTypeEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkTypeEntry {
    key: String,
    label: String,
    #[allow(dead_code)]
    definition: String,
    category: String,
    parent: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JurisdictionTable {
    jurisdictions: Vec<JurisdictionEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JurisdictionEntry {
    key: String,
    name: String,
    short_name: Option<String>,
    branch: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RelationTypeTable {
    relation_types: Vec<RelationTypeEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RelationTypeEntry {
    key: String,
}

fn read<T: serde::de::DeserializeOwned>(path: &str) -> T {
    println!("cargo:rerun-if-changed={path}");
    let source = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    toml::from_str(&source).unwrap_or_else(|e| panic!("parse {path}: {e}"))
}

/// The folded words of a name: lower case, no accents, split on anything
/// that is not an ASCII letter or digit.
fn name_words(name: &str) -> Vec<String> {
    let folded: String = name
        .chars()
        .filter(|c| !is_combining(*c))
        .map(fold_char)
        .collect();
    folded
        .split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

fn catalogues() -> String {
    let work_types: WorkTypeTable = read(WORK_TYPES);
    let jurisdictions: JurisdictionTable = read(JURISDICTIONS);
    let relation_types: RelationTypeTable = read(RELATION_TYPES);
    let mut output = String::new();

    let keys: HashSet<_> = work_types.types.iter().map(|t| t.key.as_str()).collect();
    assert_eq!(
        keys.len(),
        work_types.types.len(),
        "duplicate Work Type key"
    );
    writeln!(output, "pub const WORK_TYPES: &[WorkType] = &[").unwrap();
    for t in &work_types.types {
        // The reading context of the catalogue is the Work Kind.
        let kind = match t.category.as_str() {
            "normatif" => "NormativeAct",
            "judiciaire" => "CaseLaw",
            other => panic!("{}: unknown category {other:?}", t.key),
        };
        if let Some(parent) = &t.parent {
            assert!(
                keys.contains(parent.as_str()),
                "{}: unknown parent {parent}",
                t.key
            );
        }
        writeln!(
            output,
            "    WorkType {{ key: {:?}, name: {:?}, kind: WorkKind::{kind}, parent: {:?} }},",
            t.key, t.label, t.parent
        )
        .unwrap();
    }
    writeln!(output, "];\n").unwrap();

    let abbreviation =
        |j: &JurisdictionEntry| name_words(j.short_name.as_deref().unwrap_or("")).concat();
    let mut shared = HashMap::<String, usize>::new();
    for j in &jurisdictions.jurisdictions {
        *shared.entry(abbreviation(j)).or_default() += 1;
    }
    let mut keys = HashSet::new();
    writeln!(output, "pub const JURISDICTIONS: &[Jurisdiction] = &[").unwrap();
    for j in &jurisdictions.jurisdictions {
        assert!(
            keys.insert(j.key.as_str()),
            "duplicate Jurisdiction key {}",
            j.key
        );
        let branch = match j.branch.as_str() {
            "constitutional" => "Constitutional",
            "judicial" => "Judicial",
            "administrative" => "Administrative",
            "international" => "International",
            other => panic!("{}: unknown branch {other:?}", j.key),
        };
        let words = name_words(&j.name);
        assert!(!words.is_empty(), "{}: a name needs a word", j.key);
        let short = abbreviation(j);
        let short = (!short.is_empty() && shared[&short] == 1).then_some(short);
        writeln!(
            output,
            "    Jurisdiction {{ key: {:?}, name: {:?}, words: &{words:?}, abbreviation: {short:?}, branch: JurisdictionBranch::{branch} }},",
            j.key, j.name
        )
        .unwrap();
    }
    writeln!(output, "];\n").unwrap();

    let mut keys = HashSet::new();
    writeln!(output, "pub const RELATION_TYPES: &[&str] = &[").unwrap();
    for r in &relation_types.relation_types {
        assert!(
            keys.insert(r.key.as_str()),
            "duplicate Relation Type {}",
            r.key
        );
        writeln!(output, "    {:?},", r.key).unwrap();
    }
    writeln!(output, "];").unwrap();
    output
}
