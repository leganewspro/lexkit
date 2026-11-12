//! The command line: what `normalize`, `fingerprint` and `cite` write, which the platform reads.

use std::io::Write;
use std::process::{Command, Stdio};

/// Run the binary with `args`, feed it `input`, and return the JSON lines it wrote.
fn run(args: &[&str], input: &str) -> Vec<serde_json::Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lexcite"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).expect("a line of JSON"))
        .collect()
}

#[test]
fn normalize_lines_carry_the_schema_version_and_the_fingerprint() {
    let lines = run(
        &["normalize", "--format", "jsonl"],
        r#"{"id":"a","title":"Loi n° 17/001 du 08 février 2017 fixant les règles"}"#,
    );
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["schema_version"], lexcite::OUTPUT_SCHEMA_VERSION);
    assert_eq!(lines[0]["id"], "a");
    assert_eq!(lines[0]["fingerprint"], "17/001|2017-02-08");
}

#[test]
fn fingerprint_writes_typed_numbers_in_the_fingerprint_form() {
    let lines = run(
        &["fingerprint"],
        concat!(
            r#"{"id":"1","numbers":["11-002"," 11/002 ","10 - 5","A.E."],"date":"2011-01-20"}"#,
            "\n",
            r#"{"id":"2","numbers":[],"date":"2011-01-20"}"#,
            "\n",
            r#"{"id":"3","numbers":["7"],"date":null}"#,
        ),
    );
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["schema_version"], lexcite::OUTPUT_SCHEMA_VERSION);
    assert_eq!(
        lines[0]["numbers"],
        serde_json::json!(["11/002", "10/5", "a.e."])
    );
    assert_eq!(lines[0]["fingerprint"], "10/5+11/002+a.e.|2011-01-20");
    assert!(lines[1]["fingerprint"].is_null());
    assert!(lines[2]["fingerprint"].is_null());
}

#[test]
fn cite_lines_carry_the_schema_version_and_the_positions() {
    let text = "Le présent décret abroge la loi n° 16-009 du 15 juillet 2016.";
    let lines = run(
        &["cite", "--format", "jsonl"],
        &format!(r#"{{"id":"b","text":"{text}"}}"#),
    );
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["schema_version"], lexcite::OUTPUT_SCHEMA_VERSION);
    let citation = &lines[0]["citations"][0];
    let span = citation["span"].as_array().unwrap();
    let (start, end) = (
        span[0].as_u64().unwrap() as usize,
        span[1].as_u64().unwrap() as usize,
    );
    let quote: String = text.chars().skip(start).take(end - start).collect();
    assert_eq!(citation["raw"], quote.as_str());
    assert_eq!(citation["relation"]["relation_type"], "repeals");
}
