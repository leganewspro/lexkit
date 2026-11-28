//! Reads a text line by line and writes it back as paragraphs, canonical lists and canonical tables: rules B2, B3, C1
//! to C6 and D.
//!
//! It trims each line and turns tabs into spaces, then removes quote marks, heading marks, code fences, horizontal
//! rules and page chrome. A bullet (`-`, `*`, `+`, `•`, `–`) becomes `- text`, an item numbered `n.` becomes `n. text`,
//! nested by its content column. Only `n.` counts as a list marker: `1)`, `1°` and `a)` are the numbering of the law
//! and stay text. A run of numbered items stays a list only when it counts one by one (see `list_runs`). Lists and
//! tables are separated from the paragraphs around them by a blank line, a bulleted list from a numbered one next to
//! it, and a loose list is written tight. A pipe line is a table row only inside a block of lines that start and end
//! with a pipe; a lone one, such as the `**| Juridiction :** …` header of a decision, loses its pipes and stays text.
//! A `Source :` line is flagged and kept, since it is provenance.

use std::borrow::Cow;
use std::collections::BTreeMap;

use super::list_runs::{self, Block, BlockKind};
use super::{captures, group, is_match, pattern, php, Recorder, Rule};

const PROBE_LENGTH: usize = 120;
const EDGE_SPACES: [char; 4] = [' ', '\t', '\u{00A0}', '\u{202F}'];

pattern!(QUOTE_MARKS, r"^(?:>\s?)+");
pattern!(
    RULE,
    r"^(?:-{3,}|\*{3,}|_{3,}|={3,}|(?:\*\s+){2,}\*|(?:-\s+){2,}-|(?:_\s+){2,}_|\+(?:[-=]+\+)+)$"
);
pattern!(LINK_LABEL, r"\[([^\]]*)\]\([^)]*\)");
pattern!(
    CHROME,
    r"(?i)^(?:haut de la page\.?|[-–—]\s*\d{1,4}\s*[-–—]|page\s+\d{1,4}\s*(?:sur|/|of)\s*\d{1,4})$"
);
pattern!(SOURCE, r"(?i)^source\s*:");
pattern!(HEADING_MARK, r"(?s)^#{1,6}\s+(\S.*?)(?:\s+#+)?$");
pattern!(BULLET, r"(?s)^([-*+•–▪■○●◦·])\s+(\S.*)$");
pattern!(NUMBERED, r"(?s)^(\d{1,9})\.\s+(\S.*)$");
pattern!(REMNANT_PIPES, r"^(?:\|\s*)+|(?:\s*\|)+$");
pattern!(DIVIDER_CELL, r"^:?-{2,}:?$");

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    let blocks = classified(text.split('\n'), rec);
    rendered(&list_runs::settle(blocks), rec)
}

fn classified<'a>(lines: impl Iterator<Item = &'a str>, rec: &mut Recorder) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut table: Vec<String> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut after_item = false;
    let mut item_indent = 0;

    for raw in lines {
        let (indent, content) = edges(raw, rec);
        let content = without_quotes(content, rec);

        if content.starts_with('|') {
            table.push(content);
            continue;
        }
        if !content.is_empty() && is_dropped(&content, rec) {
            continue;
        }
        if !table.is_empty() {
            blocks.extend(table_blocks(&table, rec));
            table.clear();
            stack.clear();
            after_item = false;
        }
        if content.is_empty() {
            blocks.push(Block::blank());
            after_item = false;
            continue;
        }

        let content = without_heading_mark(content, rec);
        if let Some((text, number)) = item(&content, rec) {
            let level = list_runs::level(&mut stack, indent);
            blocks.push(match number {
                None => Block::bullet(text, level),
                Some(n) => Block::ordered(text, level, n),
            });
            after_item = true;
            item_indent = indent;
            continue;
        }

        if after_item && indent >= item_indent + 2 {
            if let Some(last) = blocks.last_mut() {
                last.text = format!("{} {}", last.text, content);
                continue;
            }
        }

        if indent > 0 {
            rec.edit(
                Rule::EdgeSpaces,
                &format!("{}{}", " ".repeat(indent.min(12)), content),
                &content,
            );
        }
        blocks.push(Block::text(content));
        stack.clear();
        after_item = false;
    }

    if !table.is_empty() {
        blocks.extend(table_blocks(&table, rec));
    }
    blocks
}

/// The indentation width of the line and its content, with edge spaces and tabs removed. A tab counts four columns.
fn edges(raw: &str, rec: &mut Recorder) -> (usize, String) {
    if raw.contains('\t') {
        rec.count(Rule::Tabs, 1);
    }
    let trimmed = raw.trim_end_matches(EDGE_SPACES);
    let content = trimmed.trim_start_matches(EDGE_SPACES);
    let lead = &trimmed[..trimmed.len() - content.len()];
    if trimmed.len() != raw.len() {
        let what = if content.is_empty() {
            "whitespace-only line"
        } else {
            "trailing spaces"
        };
        rec.edit(Rule::EdgeSpaces, what, "");
    }
    let indent = lead.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum();
    (indent, content.replace('\t', " "))
}

fn without_quotes(content: String, rec: &mut Recorder) -> String {
    if !content.starts_with('>') {
        return content;
    }
    let stripped = QUOTE_MARKS
        .find(&content)
        .ok()
        .flatten()
        .map_or(content.as_str(), |m| &content[m.end()..]);
    rec.edit(Rule::Quotes, &content, php::ltrim(stripped));
    stripped.trim_start_matches(' ').to_string()
}

fn is_dropped(content: &str, rec: &mut Recorder) -> bool {
    if content.starts_with("```") || content.starts_with("~~~") {
        rec.edit(Rule::Emphasis, content, "");
        return true;
    }
    if content.starts_with(['-', '*', '_', '=', '+']) && is_match(&RULE, content) {
        rec.edit(Rule::Rules, &php::strimwidth(content, 12, ""), "");
        return true;
    }
    if content.len() > PROBE_LENGTH {
        return false;
    }
    let labels = if content.contains('[') {
        super::replace(&LINK_LABEL, content, |c| group(c, 1).to_string())
    } else {
        Cow::Borrowed(content)
    };
    let unmarked = if labels.contains(['*', '_', '`']) {
        Cow::Owned(
            labels
                .chars()
                .filter(|c| !matches!(c, '*' | '_' | '`'))
                .collect(),
        )
    } else {
        labels
    };
    let probe = php::trim(&unmarked);
    if is_match(&CHROME, probe) {
        rec.edit(Rule::PageChrome, content, "");
        return true;
    }
    if is_match(&SOURCE, probe) {
        rec.edit(Rule::SourceLine, content, content);
    }
    false
}

fn without_heading_mark(content: String, rec: &mut Recorder) -> String {
    if !content.starts_with('#') {
        return content;
    }
    let Some(c) = captures(&HEADING_MARK, &content) else {
        return content;
    };
    let text = group(&c, 1).to_string();
    rec.edit(Rule::Headings, &content, &text);
    text
}

/// The text and number of the item a line writes, or `None` when the line is no list item.
fn item(content: &str, rec: &mut Recorder) -> Option<(String, Option<u64>)> {
    if let Some(c) = captures(&BULLET, content) {
        if group(&c, 1) != "-" {
            rec.edit(Rule::Lists, content, &format!("- {}", group(&c, 2)));
        }
        return Some((group(&c, 2).to_string(), None));
    }
    let c = captures(&NUMBERED, content)?;
    Some((group(&c, 2).to_string(), Some(php::int(group(&c, 1)))))
}

/// The blocks of consecutive lines that start with a pipe: one table, or text lines when they are no table.
fn table_blocks(lines: &[String], rec: &mut Recorder) -> Vec<Block> {
    let is_table = lines.len() >= 2 && lines.iter().all(|l| l.len() > 1 && l.ends_with('|'));
    if !is_table {
        return lines
            .iter()
            .map(|line| {
                let text = super::replace(&REMNANT_PIPES, line, |_| String::new());
                let text = php::trim(&text).to_string();
                rec.edit(Rule::TableRemnant, line, &text);
                Block::text(text)
            })
            .collect();
    }

    let mut rows: Vec<Vec<String>> = Vec::new();
    for line in lines {
        let cells: Vec<String> = split_cells(&line[1..line.len() - 1])
            .into_iter()
            .map(|c| php::trim(c).to_string())
            .collect();
        if cells.iter().all(|c| is_match(&DIVIDER_CELL, c)) {
            continue;
        }
        rows.push(cells);
    }
    if rows.is_empty() {
        return Vec::new();
    }
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    for row in &mut rows {
        row.resize(width, String::new());
    }
    rec.edit(Rule::Tables, &lines[0], &row_line(&rows[0]));
    vec![Block::table(rows)]
}

/// The cells of a row between its outer pipes, split at every pipe that no backslash escapes.
fn split_cells(inner: &str) -> Vec<&str> {
    let mut cells = Vec::new();
    let mut from = 0;
    let mut previous = None;
    for (i, c) in inner.char_indices() {
        if c == '|' && previous != Some('\\') {
            cells.push(&inner[from..i]);
            from = i + 1;
        }
        previous = Some(c);
    }
    cells.push(&inner[from..]);
    cells
}

fn row_line(cells: &[String]) -> String {
    format!("| {} |", cells.join(" | "))
}

fn rendered(blocks: &[Block], rec: &mut Recorder) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut columns: BTreeMap<usize, usize> = BTreeMap::new();
    let mut previous: Option<&Block> = None;
    let mut stacked = false;

    for (index, block) in blocks.iter().enumerate() {
        let last_is_blank = lines.last().map(String::is_empty);
        if block.kind == BlockKind::Blank {
            if last_is_blank == Some(false) && !between_items(blocks, index, previous) {
                lines.push(String::new());
            } else if last_is_blank == Some(true) && !stacked {
                rec.count(Rule::BlankLines, 1);
                stacked = true;
            }
            continue;
        }
        stacked = false;

        let starts_list = block.is_item()
            && previous
                .is_some_and(|p| !p.is_item() || (p.kind != block.kind && p.level == block.level));
        let leaves_list = !block.is_item() && previous.is_some_and(|p| p.kind != BlockKind::Text);
        let is_table = block.kind == BlockKind::Table;
        let after_table = previous.is_some_and(|p| p.kind == BlockKind::Table);
        if last_is_blank == Some(false) && (starts_list || leaves_list || is_table || after_table) {
            lines.push(String::new());
        }

        if block.is_item() {
            let deepest = columns.keys().next_back().map_or(0, |&k| k + 1);
            let level = block.level.min(deepest);
            let prefix = if level == 0 {
                String::new()
            } else {
                " ".repeat(columns[&(level - 1)])
            };
            let marker = match block.kind {
                BlockKind::Ordered => format!("{}. ", block.number.unwrap_or(0)),
                _ => "- ".to_string(),
            };
            columns.insert(level, prefix.len() + marker.len());
            columns.retain(|&open, _| open <= level);
            lines.push(format!("{prefix}{marker}{}", block.text));
        } else if is_table {
            columns.clear();
            lines.extend(table_lines(&block.rows));
        } else {
            columns.clear();
            lines.push(block.text.clone());
        }
        previous = Some(block);
    }
    lines.join("\n")
}

/// Whether a blank block sits between two items of one list, which a tight list does not write.
fn between_items(blocks: &[Block], index: usize, previous: Option<&Block>) -> bool {
    if !previous.is_some_and(Block::is_item) {
        return false;
    }
    blocks[index + 1..]
        .iter()
        .find(|b| b.kind != BlockKind::Blank)
        .is_some_and(Block::is_item)
}

fn table_lines(rows: &[Vec<String>]) -> Vec<String> {
    let mut lines = vec![row_line(&rows[0])];
    lines.push(row_line(&vec!["---".to_string(); rows[0].len()]));
    lines.extend(rows[1..].iter().map(|r| row_line(r)));
    lines
}
