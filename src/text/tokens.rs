//! Folded tokens of a stretch of text, for rules that read words in order.

use super::{is_combining, Text};

/// Folded tokens of `[s, e)`: words and numbers, commas, and `|` for a stronger stop.
pub fn tokens(t: &Text, s: usize, e: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let fold = &t.fold[s..e];
    for (i, &c) in fold.iter().enumerate() {
        if is_combining(c) {
            continue;
        }
        // A hyphen between letters is part of the word (`sous-section`).
        let inner_hyphen =
            c == '-' && !cur.is_empty() && fold.get(i + 1).is_some_and(|n| n.is_alphabetic());
        if c.is_alphanumeric() || inner_hyphen {
            cur.push(c);
            continue;
        }
        if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        // The dot of an abbreviation (`art. 3`, `al. 2`) is no boundary.
        let abbreviation = c == '.'
            && out
                .last()
                .is_some_and(|w: &String| matches!(w.as_str(), "art" | "arts" | "al" | "als"));
        if c == ',' {
            out.push(",".into());
        } else if !abbreviation && matches!(c, ':' | ';' | '.' | '(' | ')' | '-' | '–' | '—') {
            // A boundary: `Article 2 : Le Décret …` heads this text's article.
            out.push("|".into());
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}
