//! The blocks of a text while the block step reads it, and the decision of which list lines are a list.
//!
//! A numbered line is a list item only inside a run that starts at 1 and counts one by one, because Markdown numbers a
//! list itself from its first item and would renumber a run that starts at 36. The nesting level of an item follows
//! from its indentation. This is the platform's `CleanupBlock` and `ListRuns`.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BlockKind {
    Blank,
    Text,
    Bullet,
    Ordered,
    Table,
}

/// One block: its kind, its text, and for a list item its nesting level and number. A table holds its rows.
#[derive(Debug, Clone)]
pub(super) struct Block {
    pub kind: BlockKind,
    pub text: String,
    pub level: usize,
    pub number: Option<u64>,
    pub rows: Vec<Vec<String>>,
}

impl Block {
    fn new(kind: BlockKind, text: String, level: usize, number: Option<u64>) -> Self {
        Block {
            kind,
            text,
            level,
            number,
            rows: Vec::new(),
        }
    }

    pub fn blank() -> Self {
        Block::new(BlockKind::Blank, String::new(), 0, None)
    }

    pub fn text(text: String) -> Self {
        Block::new(BlockKind::Text, text, 0, None)
    }

    pub fn bullet(text: String, level: usize) -> Self {
        Block::new(BlockKind::Bullet, text, level, None)
    }

    pub fn ordered(text: String, level: usize, number: u64) -> Self {
        Block::new(BlockKind::Ordered, text, level, Some(number))
    }

    pub fn table(rows: Vec<Vec<String>>) -> Self {
        Block {
            rows,
            ..Block::new(BlockKind::Table, String::new(), 0, None)
        }
    }

    pub fn is_item(&self) -> bool {
        matches!(self.kind, BlockKind::Bullet | BlockKind::Ordered)
    }

    /// The item written as a paragraph line, with its marker kept as text.
    fn as_text(&self) -> Self {
        Block::text(format!("{}. {}", self.number.unwrap_or(0), self.text))
    }
}

/// The nesting level of an item from the indentation of the open items, keeping the stack up to date. An indentation
/// within one space of the open item is the same level, as Markdown reads it.
pub(super) fn level(stack: &mut Vec<usize>, indent: usize) -> usize {
    while stack.last().is_some_and(|&last| indent + 2 <= last) {
        stack.pop();
    }
    if stack.last().is_none_or(|&last| indent >= last + 2) {
        stack.push(indent);
    }
    stack.len() - 1
}

/// Keeps a run of numbered items as a list only when it counts from 1, one by one, and no other list run precedes it
/// at its level without a paragraph between. The items of any other run are written back as paragraph lines that keep
/// their marker.
pub(super) fn settle(mut blocks: Vec<Block>) -> Vec<Block> {
    let mut runs: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut follows: BTreeSet<usize> = BTreeSet::new();
    let mut demoted: BTreeSet<usize> = BTreeSet::new();

    for index in 0..blocks.len() {
        let kind = blocks[index].kind;
        let level = blocks[index].level;
        match kind {
            BlockKind::Ordered => {
                close(&mut blocks, &mut runs, &mut demoted, |open| open > level);
                if let Some(run) = runs.get(&level) {
                    let previous = blocks[*run.last().expect("a run has an item")].number;
                    if let (Some(previous), Some(number)) = (previous, blocks[index].number) {
                        if number == previous + 1 {
                            runs.get_mut(&level).expect("run").push(index);
                            continue;
                        }
                    }
                    if blocks[run[0]].number == Some(1) && !demoted.contains(&level) {
                        follows.insert(level);
                    }
                }
                close(&mut blocks, &mut runs, &mut demoted, |open| open == level);
                runs.insert(level, vec![index]);
                if follows.contains(&level) {
                    demoted.insert(level);
                }
            }
            BlockKind::Bullet => {
                close(&mut blocks, &mut runs, &mut demoted, |open| open >= level);
                follows.retain(|&open| open < level);
            }
            BlockKind::Blank => {}
            BlockKind::Text | BlockKind::Table => {
                close(&mut blocks, &mut runs, &mut demoted, |_| true);
                follows.clear();
            }
        }
    }
    close(&mut blocks, &mut runs, &mut demoted, |_| true);
    blocks
}

fn close(
    blocks: &mut [Block],
    runs: &mut BTreeMap<usize, Vec<usize>>,
    demoted: &mut BTreeSet<usize>,
    levels: impl Fn(usize) -> bool,
) {
    let closing: Vec<usize> = runs.keys().copied().filter(|&l| levels(l)).collect();
    for level in closing {
        let run = runs.remove(&level).expect("open run");
        let forced = demoted.remove(&level);
        if !forced && blocks[run[0]].number == Some(1) {
            continue;
        }
        for index in run {
            blocks[index] = blocks[index].as_text();
        }
    }
}
