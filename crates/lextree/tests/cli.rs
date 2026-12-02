//! The CLI reads and writes JSON Lines, including the TOC exchanged during review.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};

fn run(command: &str, input: &str) -> (bool, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lextree"))
        .arg(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn answers_every_line_in_order() {
    let (ok, out, _) = run(
        "clean",
        "{\"id\":\"b\",\"text\":\"Le  **Président**\"}\n{\"id\":7,\"text\":\"\"}\n",
    );
    assert!(ok);
    let lines: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["id"], "b");
    assert_eq!(lines[0]["text"], "Le Président");
    assert_eq!(lines[0]["schema_version"], 1);
    assert_eq!(lines[0]["rules_version"], 2);
    assert_eq!(lines[0]["counts"], serde_json::json!({"B4": 1, "C7": 1}));
    assert_eq!(lines[1]["id"], 7);
    assert_eq!(lines[1]["text"], "");
    assert_eq!(lines[1]["counts"], serde_json::json!({}));
}

#[test]
fn refuses_a_line_that_is_not_json() {
    let (ok, _, err) = run("clean", "{\"id\":\"a\",\"text\":\"x\"}\nnot json\n");
    assert!(!ok);
    assert!(err.contains("line 2"), "{err}");
}

#[test]
fn applies_the_reviewed_toc_from_the_command_line() {
    let text = "Article 1. Texte.\nArticle 2. Suite.\n";
    let request = json!({ "id": "draft", "text": text }).to_string();
    let (ok, out, err) = run("toc", &request);
    assert!(ok, "{err}");
    let mut proposal: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(proposal["id"], "draft");
    assert_eq!(proposal["schema_version"], 1);
    let id = proposal.as_object_mut().unwrap().remove("id").unwrap();
    proposal["entries"].as_array_mut().unwrap().remove(0);
    let mut request = json!({ "id": id, "text": text, "toc": proposal });

    let input = request.to_string();
    let (ok, out, err) = run("apply", &input);
    assert!(ok, "{err}");
    let result: Value = serde_json::from_str(&out).unwrap();
    let content = &result["body"]["content"];
    assert_eq!(result["id"], "draft");
    assert_eq!(result["schema_version"], 1);
    assert_eq!(result["body"]["kind"], "body");
    assert_eq!(content[0]["text"], "Article 1. Texte.\n");
    assert_eq!(content[1]["unit"]["number"], "2");
    assert_eq!(content[1]["unit"]["content"][0]["text"], " Suite.\n");
    assert_eq!(run("apply", &input), (true, out, String::new()));

    request["text"] = json!("Article 1. Autre texte.\nArticle 2. Suite.\n");
    let (ok, out, err) = run("apply", &request.to_string());
    assert!(!ok);
    assert!(out.is_empty());
    assert!(err.contains("line 1: TOC source digest"), "{err}");
}
