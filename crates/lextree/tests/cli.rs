//! `lextree clean` reads JSON lines and answers each one, in order, with its schema and rule versions.

use std::io::Write;
use std::process::{Command, Stdio};

fn run(input: &str) -> (bool, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lextree"))
        .arg("clean")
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
    let (ok, out, _) =
        run("{\"id\":\"b\",\"text\":\"Le  **Président**\"}\n{\"id\":7,\"text\":\"\"}\n");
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
    let (ok, _, err) = run("{\"id\":\"a\",\"text\":\"x\"}\nnot json\n");
    assert!(!ok);
    assert!(err.contains("line 2"), "{err}");
}
