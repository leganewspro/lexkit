//! The JSON Schemas of the output lines (`schema/output/`) describe what `normalize`, `cite` and `identify`
//! write, so a consumer can generate types from them. Every line the binary writes here must validate.

use std::io::Write;
use std::process::{Command, Stdio};

use jsonschema::JSONSchema;
use serde_json::Value;

fn schema(name: &str) -> JSONSchema {
    let path = format!("{}/schema/output/{name}", env!("CARGO_MANIFEST_DIR"));
    let schema: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    JSONSchema::compile(&schema).expect("a valid schema")
}

fn run(args: &[&str], input: &str) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lexcite"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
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
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn assert_valid(schema: &JSONSchema, lines: &[Value]) {
    assert!(!lines.is_empty());
    for line in lines {
        if let Err(errors) = schema.validate(line) {
            let messages: Vec<String> = errors
                .map(|e| format!("{e} at {}", e.instance_path))
                .collect();
            panic!("{line}\n{}", messages.join("\n"));
        }
    }
}

#[test]
fn normalize_lines_follow_their_schema() {
    let titles = [
        "Loi n° 26/017 du 30 juin 2026 modifiant la loi n°17/001 du 08 février 2017",
        "Arrêté interministériel n° 002/CAB/MIN/ECN-T/2013 et n° 924/CAB/MIN/FINANCES/2013 du 5 août 2013 portant x",
        "CSJ : A c/ B - Arrêt RC 1344 du 31 janvier 1990",
        "Une loi sans numéro",
    ];
    let input: String = titles
        .iter()
        .enumerate()
        .map(|(i, t)| format!("{}\n", serde_json::json!({"id": i.to_string(), "title": t})))
        .collect();
    assert_valid(
        &schema("normalize.v4.schema.json"),
        &run(&["normalize", "--format", "jsonl"], &input),
    );
}

#[test]
fn cite_lines_follow_their_schema() {
    let text = "Vu la loi n° 16-009 du 15 juillet 2016 ; abroge l'article 3 de la loi n° 11/002 du 20 janvier 2011, modifiée par le décret n° 13/056 du 21 octobre 2013.";
    let input = format!("{}\n", serde_json::json!({"id": "0", "text": text}));
    let lines = run(&["cite", "--format", "jsonl"], &input);
    assert_valid(&schema("cite.v4.schema.json"), &lines);
    assert!(lines[0]["citations"].as_array().unwrap().len() >= 3);
}

#[test]
fn identify_lines_follow_their_schema() {
    let input = concat!(
        r#"{"id":"1","work_type":"loi","numbers":["11-002"],"date":"2011-01-20"}"#,
        "\n",
        r#"{"id":"2","work_type":null,"numbers":["7"],"date":"2011-01-20"}"#,
        "\n",
        r#"{"id":"3","work_type":"loi","numbers":[],"date":null}"#,
    );
    assert_valid(
        &schema("identify.v4.schema.json"),
        &run(&["identify"], input),
    );
}
