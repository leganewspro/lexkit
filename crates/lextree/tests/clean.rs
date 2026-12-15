//! The cleanup gives what the platform's PHP pipeline gave.
//!
//! `data/clean_cases.v1.jsonl` holds the cases of the platform's `TextCleanupPipelineTest`, exported from its data
//! providers. `fixtures/synthetic/` holds made-up texts in the shape of the legacy texts (CRLF kept, see
//! `.gitattributes`) that together fire every rule the legacy texts fire, and `data/synthetic_fixtures.v1.jsonl` the
//! Working Text and counts lextree writes for each, as a regression check. The platform's own legacy texts are not
//! part of this repository: set `LEXTREE_FIXTURES` to a directory holding them and their
//! `clean_fixtures.v1.jsonl` (written by the PHP pipeline) to check them too. The other tests are the platform's
//! single tests, rewritten.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use lextree::clean::{clean, residue, Rule};
use serde::Deserialize;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name)
}

fn text(source: &str) -> String {
    clean(source).text
}

#[derive(Deserialize)]
struct Case {
    group: String,
    name: String,
    source: String,
    expected: String,
}

#[test]
fn the_platform_test_cases_give_the_same_text() {
    let cases = fs::read_to_string(data("data/clean_cases.v1.jsonl")).unwrap();
    let mut failures = Vec::new();
    for line in cases.lines() {
        let case: Case = serde_json::from_str(line).unwrap();
        let got = text(&case.source);
        if got != case.expected {
            failures.push(format!(
                "{} / {}: expected {:?}, got {:?}",
                case.group, case.name, case.expected, got
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[derive(Deserialize)]
struct Fixture {
    name: String,
    text: String,
    counts: BTreeMap<String, u64>,
}

/// The fixtures in this repository, then those of `LEXTREE_FIXTURES` when it is set, each with its source text.
fn fixtures() -> Vec<(Fixture, String)> {
    let mut dirs = vec![(data("fixtures"), data("data/synthetic_fixtures.v1.jsonl"))];
    if let Some(dir) = std::env::var_os("LEXTREE_FIXTURES") {
        let dir = PathBuf::from(dir);
        let list = dir.join("clean_fixtures.v1.jsonl");
        dirs.push((dir, list));
    }
    let mut all = Vec::new();
    for (dir, list) in dirs {
        for line in fs::read_to_string(&list).unwrap().lines() {
            let fixture: Fixture = serde_json::from_str(line).unwrap();
            let source = fs::read_to_string(dir.join(&fixture.name)).unwrap();
            all.push((fixture, source));
        }
    }
    all
}

#[test]
fn the_fixtures_give_the_same_working_text_and_counts() {
    let fixtures = fixtures();
    assert!(fixtures.len() >= 3);
    for (fixture, source) in fixtures {
        let cleaned = clean(&source);
        assert_eq!(cleaned.text, fixture.text, "{}", fixture.name);
        let counts: BTreeMap<String, u64> = cleaned
            .report
            .counts()
            .into_iter()
            .map(|(r, n)| (r.code().to_string(), n))
            .collect();
        assert_eq!(counts, fixture.counts, "{}", fixture.name);
    }
}

#[test]
fn a_real_text_leaves_no_noise_and_settles() {
    for (fixture, source) in fixtures() {
        let cleaned = clean(&source);
        assert!(!cleaned.text.is_empty(), "{}", fixture.name);
        let noise: Vec<_> = residue(&cleaned.text)
            .into_iter()
            .filter(|(_, n)| *n > 0)
            .collect();
        assert!(noise.is_empty(), "{}: {noise:?}", fixture.name);
        assert_eq!(
            text(&cleaned.text),
            cleaned.text,
            "{}: a second run changed it",
            fixture.name
        );
        assert!(cleaned.report.edits() > 0, "{}", fixture.name);
    }
}

#[test]
fn bold_headings_glued_to_the_text_before_are_cut_before_their_markers_go() {
    assert_eq!(
        text("[1] Modifié par la loi. 1er**Article. 83.** Le texte suit."),
        "[1] Modifié par la loi. 1er\nArticle. 83. Le texte suit."
    );
}

#[test]
fn footnotes_and_amendment_markers_stay_as_text() {
    let source = "Article 5\n\n►1[ Le texte modifié ]1\n\n[1] Modifié et complété par la L. 16-008 du 15 juillet 2016, article 1er";
    assert_eq!(text(source), source);
}

#[test]
fn a_source_that_is_only_chrome_gives_an_empty_working_text() {
    assert_eq!(text("Haut de la page\n\n---\n"), "");
}

#[test]
fn the_report_counts_every_rule_that_fired() {
    let report = clean("Le  **Président**  \r\n\r\n\r\n\r\n---\r\n- un\r\nJ&amp;GS").report;
    assert!(report.count(Rule::LineBreaks) > 0);
    assert_eq!(report.count(Rule::Entities), 1);
    assert_eq!(report.count(Rule::Emphasis), 1);
    assert_eq!(report.count(Rule::Rules), 1);
    assert_eq!(report.count(Rule::BlankLines), 1);
    assert!(report.edits() > 0);
    assert_eq!(report.samples[0].rule, Rule::Entities);
}

#[test]
fn a_sample_holds_a_short_piece_of_the_text() {
    let source = format!("{} &amp; {}", "x".repeat(500), "y".repeat(500));
    for sample in clean(&source).report.samples {
        assert!(sample.before.chars().count() <= 80);
    }
}

#[test]
fn the_report_keeps_five_samples_per_rule_and_counts_all() {
    let report = clean(&"a &amp; b\n".repeat(20)).report;
    assert_eq!(report.count(Rule::Entities), 20);
    let kept = report
        .samples
        .iter()
        .filter(|s| s.rule == Rule::Entities)
        .count();
    assert_eq!(kept, 5);
}

#[test]
fn the_report_serializes_as_the_platform_reads_it() {
    let report = clean("a &amp; b").report;
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["counts"], serde_json::json!({"A4": 1}));
    assert_eq!(
        json["samples"][0],
        serde_json::json!({"rule": "A4", "before": "&amp;", "after": "&"})
    );
}

#[test]
fn a_joined_list_item_is_separated_from_the_list_after_it_in_one_run() {
    // The bullet ends on « la », so B6 joins the bold line to it. The joined item then borders a numbered list, which
    // the block step separates with a blank line: the first run must write it, or a second run would.
    for source in [
        "+ dommages-intérêts arrêt été la\n**la Président Cour.**\n3. Cour arrêt",
        "1. Texte arrêt\n2. Texte de\nla Cour.\nété arrêt premier",
    ] {
        let once = text(source);
        assert_eq!(text(&once), once, "a second run changed {source:?}");
    }
    assert_eq!(
        text("+ dommages-intérêts arrêt été la\n**la Président Cour.**\n3. Cour arrêt"),
        "- dommages-intérêts arrêt été la la Président Cour.\n\n3. Cour arrêt"
    );
}
