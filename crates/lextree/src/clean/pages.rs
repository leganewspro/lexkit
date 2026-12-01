//! Removes the running headers, footers and page numbers of a paginated text, then joins its pages: rule D3.
//!
//! `pdftotext` ends each page with a form feed and repeats the page's furniture on every page: a journal's running
//! title, the page number. Left in place, that furniture sits in the middle of any sentence that runs over two pages,
//! and the wrapped-lines rule cannot join it back. This step runs first, while the form feeds still mark the pages.
//!
//! A line is furniture when the same line, digits aside (« page 7 » and « page 8 » are one line), opens or closes at
//! least two pages in five, and at least three pages. Only the first and last three lines of a page are read, and
//! only there are lines removed, so a phrase repeated in the body of the text stays. A heading is never furniture,
//! even when an article starts each page. Once the furniture is gone, the pages are joined with a line break and
//! without the blank lines around the page edge, so the end of one page meets the start of the next. A text without
//! form feeds, or with fewer than three pages, keeps its layout.
//!
//! A caller who knows a source can also name its furniture, written as the lines read with `#` for any number
//! (« Journal Officiel – Numéro spécial – # octobre # – Code de Travail », « Page # »). A named line is removed
//! wherever it stands as a whole line, with or without form feeds, so it also reaches text pasted from a PDF viewer.

use std::collections::{HashMap, HashSet};

use super::{is_match, pattern, Recorder, Rule};

/// How many lines at each edge of a page may hold its furniture.
const EDGE_LINES: usize = 3;

/// The fewest pages a line must edge before it counts as furniture.
const MIN_PAGES: usize = 3;

pattern!(
    HEADING_LINE,
    concat!(
        r"(?i)^\**(?:pr[ée]ambule|livre|partie|titre|chapitre|sous-section|section|paragraphe|article|art|annexe)",
        r"(?![\p{L}])\.?\s*(?:\d+|[IVXLCDM]{1,8}\b|premier|première|unique|er\b|$)"
    )
);

pub(super) fn process(text: &str, named: &[String], rec: &mut Recorder) -> String {
    let named: HashSet<String> = named
        .iter()
        .map(|line| shape(line))
        .filter(|shape| !shape.is_empty())
        .collect();
    let pages: Vec<Vec<&str>> = text
        .split('\x0C')
        .map(|page| page.split('\n').collect())
        .collect();

    if pages.len() < MIN_PAGES {
        if named.is_empty() {
            return text.to_string();
        }

        return text
            .split('\n')
            .filter(|line| !remove_named(line, &named, rec))
            .collect::<Vec<_>>()
            .join("\n");
    }

    let detected = furniture(&pages);
    let mut joined: Vec<&str> = Vec::new();

    for page in &pages {
        let edges = edge_lines(page);
        let kept: Vec<&str> = page
            .iter()
            .enumerate()
            .filter(|(i, line)| {
                if remove_named(line, &named, rec) {
                    return false;
                }
                let is_furniture = edges.contains(i) && detected.contains(&shape(line));
                if is_furniture {
                    rec.edit(Rule::PageFurniture, line.trim(), "");
                }
                !is_furniture
            })
            .map(|(_, line)| *line)
            .collect();
        let start = kept.iter().position(|line| !line.trim().is_empty());
        let end = kept.iter().rposition(|line| !line.trim().is_empty());

        if let (Some(start), Some(end)) = (start, end) {
            joined.extend(&kept[start..=end]);
        }
    }

    joined.join("\n")
}

/// Whether the line is furniture the caller named; a named line is recorded as removed.
fn remove_named(line: &str, named: &HashSet<String>, rec: &mut Recorder) -> bool {
    let is_named = !named.is_empty() && named.contains(&shape(line));
    if is_named {
        rec.edit(Rule::PageFurniture, line.trim(), "");
    }
    is_named
}

/// The line shapes that edge enough pages to be furniture.
fn furniture(pages: &[Vec<&str>]) -> HashSet<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();

    for page in pages {
        let shapes: HashSet<String> = edge_lines(page)
            .into_iter()
            .map(|i| page[i])
            .filter(|line| !is_match(&HEADING_LINE, line.trim()))
            .map(shape)
            .collect();
        for shape in shapes {
            *seen.entry(shape).or_default() += 1;
        }
    }

    let needed = MIN_PAGES.max((pages.len() * 2).div_ceil(5));
    seen.into_iter()
        .filter(|(_, count)| *count >= needed)
        .map(|(shape, _)| shape)
        .collect()
}

/// The indexes of the first and last few non-blank lines of a page.
fn edge_lines(page: &[&str]) -> HashSet<usize> {
    let filled: Vec<usize> = (0..page.len())
        .filter(|&i| !page[i].trim().is_empty())
        .collect();
    filled
        .iter()
        .take(EDGE_LINES)
        .chain(filled.iter().rev().take(EDGE_LINES))
        .copied()
        .collect()
}

/// A line reduced to what stays the same from page to page: lowercase, single spaces, each run of digits as `#`.
fn shape(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_digits = false;
    let mut in_space = false;

    for c in line.trim().chars() {
        if c.is_ascii_digit() {
            if !in_digits {
                out.push('#');
            }
            in_digits = true;
            in_space = false;
            continue;
        }
        in_digits = false;
        if c.is_whitespace() {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
            continue;
        }
        in_space = false;
        out.extend(c.to_lowercase());
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(text: &str) -> String {
        process(text, &[], &mut Recorder::default())
    }

    fn page(number: usize, body: &str) -> String {
        format!("Journal Officiel – Numéro spécial – 25 octobre 2002 – Code de Travail\n{number}\n{body}\n\n")
    }

    #[test]
    fn a_running_title_and_page_numbers_are_removed_and_pages_meet() {
        let text = [
            page(6, "Article 2 :\nLes enfants en vue de leur"),
            page(
                7,
                "utilisation dans des conflits armés ;\nb) l'offre d'un enfant.",
            ),
            page(8, "Article 4 :\nLe travail forcé est interdit."),
        ]
        .join("\x0C");

        assert_eq!(
            strip(&text),
            concat!(
                "Article 2 :\nLes enfants en vue de leur\n",
                "utilisation dans des conflits armés ;\nb) l'offre d'un enfant.\n",
                "Article 4 :\nLe travail forcé est interdit."
            )
        );
    }

    #[test]
    fn the_same_phrase_in_the_body_of_a_page_stays() {
        let body = "Un.\nDeux.\nTrois.\nCode de Travail\nQuatre.\nCinq.\nSix.";
        let text = [page(1, body), page(2, "Fin."), page(3, "Fin.")].join("\x0C");

        assert!(strip(&text).contains("\nCode de Travail\n"));
    }

    #[test]
    fn an_article_opening_every_page_is_not_furniture() {
        let text = [
            "Article 1er :\nUn.",
            "Article 2 :\nDeux.",
            "Article 3 :\nTrois.",
        ]
        .join("\x0C");

        assert_eq!(
            strip(&text),
            "Article 1er :\nUn.\nArticle 2 :\nDeux.\nArticle 3 :\nTrois."
        );
    }

    #[test]
    fn a_text_without_pages_is_left_alone() {
        let text = "Journal Officiel\n7\nLe texte.";

        assert_eq!(strip(text), text);
    }

    #[test]
    fn a_named_line_is_removed_without_form_feeds() {
        let named =
            ["Journal Officiel – Numéro spécial – # octobre # – Code de Travail".to_string()];
        let text = "en vue de leur\nJournal Officiel – Numéro spécial – 25 octobre 2002 – Code de Travail\nutilisation ;";

        assert_eq!(
            process(text, &named, &mut Recorder::default()),
            "en vue de leur\nutilisation ;"
        );
    }

    #[test]
    fn a_named_line_inside_a_longer_line_stays() {
        let named = ["Page #".to_string()];
        let text = "Voir la page 12 du rapport.\nPage 12";

        assert_eq!(
            process(text, &named, &mut Recorder::default()),
            "Voir la page 12 du rapport."
        );
    }

    #[test]
    fn each_removed_line_is_counted() {
        let mut rec = Recorder::default();
        let text = [page(1, "Un."), page(2, "Deux."), page(3, "Trois.")].join("\x0C");
        process(&text, &[], &mut rec);

        assert_eq!(rec.build().count(Rule::PageFurniture), 6);
    }
}
