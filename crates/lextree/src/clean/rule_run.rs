//! Turns a run of hyphens inside a line into a line break: rule C4a.
//!
//! Old texts lay out a header with hyphens, on a line of their own and inside the line: `(OHADA) ------------- COUR
//! COMMUNE DE JUSTICE ------- Assemblée plénière -----`, or `-----La Cour Commune de Justice` glued to the sentence it
//! opens. Five hyphens or more are never punctuation, so each run ends the line it is in, and a run at the start or the
//! end of a line just goes. A line that is only a rule (the block step drops it as rule C4) and a table row (its
//! separator row is made of hyphens) are left alone. A shorter run, such as the `---` of a typed dash, stays.

use super::{group, is_match, pattern, php, replace, Recorder, Rule};

pattern!(RUN, r"[ \t]*-{5,}[ \t]*");
pattern!(RULE_LINE, r"^(?:-+|(?:-\s+)+-)$");

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    if !text.contains("-----") {
        return text.to_string();
    }
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if is_left_to_block_step(line) || !is_match(&RUN, line) {
            lines.push(line.to_string());
            continue;
        }
        let broken = replace(&RUN, line, |c| {
            rec.edit(
                Rule::RuleRuns,
                &php::strimwidth(php::trim(group(c, 0)), 12, ""),
                "line break",
            );
            "\n".into()
        });
        for piece in broken.split('\n') {
            if !php::trim(piece).is_empty() {
                lines.push(piece.to_string());
            }
        }
    }
    lines.join("\n")
}

fn is_left_to_block_step(line: &str) -> bool {
    let trimmed = php::trim(line);
    trimmed.is_empty() || trimmed.starts_with('|') || is_match(&RULE_LINE, trimmed)
}
