//! Joins the lines a converter cut inside a sentence: rule B6.
//!
//! A PDF or a scan keeps the width of its page, so `pdftotext` writes a sentence as several lines. A Working Text
//! reads one paragraph per line, so a line that stops mid-sentence is rejoined with the line that continues it, with
//! one space between them. The step only reads the layout and keeps every word.
//!
//! In a paragraph wrapped at the page width, every line but the last one runs close to that width. So a line is
//! joined to the next one only when it is long for this text and does not end a sentence, and the next line reads as
//! its continuation: it does not open a paragraph of its own (« Vu », « Considérant », « Attendu », « Fait à »). The
//! width is read from the text itself, so a narrow two-column PDF reflows too, while short lines laid out on purpose
//! (a court's composition, a list of signatories) stay apart. A chain of joins is kept only when its last line ends a
//! sentence (`.`, `;`, `:`, `!`, `?`), so a title block or a signature that never ends with punctuation stays as it was.
//!
//! Some lines are never joined, before or after: a blank line, a heading (« Article 3 », « TITRE II »), a line
//! in capitals, a page number, a table line. A list line (`- `, `1. `) or an enumerated line (« 1° », « a) ») starts
//! a new paragraph, but can take its own continuation. A line ending with a hyphen is left alone, since the hyphen
//! may belong to the word (« Kasaï-Oriental »).

use super::{is_match, pattern, Recorder, Rule};

/// A line at least this long, in characters, always reads as wrapped at the page width.
const WRAPPED_WIDTH: usize = 50;

/// The shortest width a narrow text may lower the threshold to.
const NARROWEST_WIDTH: usize = 30;

pattern!(
    HEADING_LINE,
    concat!(
        r"(?i)^\**(?:pr[ée]ambule|livre|partie|titre|chapitre|sous-section|section|paragraphe|article|art|annexe)",
        r"(?![\p{L}])\.?\s*(?:\d+|[IVXLCDM]{1,8}\b|premier|première|unique|er\b|$)"
    )
);
pattern!(
    PAGE_NUMBER,
    r"(?i)^[-–—]?\s*(?:page\s*)?\d{1,4}(?:\s*(?:/|sur)\s*\d{1,4})?\s*[-–—]?$"
);
pattern!(
    ENUMERATION,
    r"^(?:-\s|\d+\.\s|\d+\s?°|\d+\)|[a-zA-Z]\)|[ivxIVX]{1,6}\)|[•·▪–—*]\s)"
);
pattern!(
    OPENER,
    r"(?i)^(?:vu|considérant|attendu|sur\s+le|sur\s+la|par\s+ces\s+motifs|décide|arrête|ordonne|fait\s+à)(?![\p{L}])"
);
pattern!(SENTENCE_END, r#"[.;:!?…]["»”’)\]]*$"#);

pub(super) fn process(text: &str, rec: &mut Recorder) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let width = wrap_width(&lines);
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut chain: Vec<&str> = Vec::new();

    for line in lines {
        if let Some(&last) = chain.last() {
            if continues(last, line, width) {
                chain.push(line);
                continue;
            }
            flush(&mut chain, &mut out, rec);
        }

        if is_fixed(line) {
            out.push(line.to_string());
        } else {
            chain.push(line);
        }
    }
    flush(&mut chain, &mut out, rec);

    out.join("\n")
}

/// Writes a chain of lines: joined when it ends a sentence, as it was otherwise.
fn flush(chain: &mut Vec<&str>, out: &mut Vec<String>, rec: &mut Recorder) {
    if chain.len() > 1 && chain.last().is_some_and(|line| ends_sentence(line)) {
        for pair in chain.windows(2) {
            rec.edit(
                Rule::WrappedLines,
                &format!("{}⏎{}", tail(pair[0]), pair[1]),
                &format!("{} {}", tail(pair[0]), pair[1]),
            );
        }
        out.push(chain.join(" "));
    } else {
        out.extend(chain.iter().map(|line| (*line).to_string()));
    }
    chain.clear();
}

/// The length from which a line reads as wrapped: three quarters of the length most prose lines stay under, and
/// never more than [`WRAPPED_WIDTH`]. Headings, page numbers and other fixed lines do not count.
fn wrap_width(lines: &[&str]) -> usize {
    let mut lengths: Vec<usize> = lines
        .iter()
        .filter(|line| !is_fixed(line))
        .map(|line| line.chars().count())
        .collect();
    if lengths.is_empty() {
        return WRAPPED_WIDTH;
    }
    lengths.sort_unstable();
    let typical = lengths[(lengths.len() * 9 / 10).min(lengths.len() - 1)];
    (typical * 3 / 4).clamp(NARROWEST_WIDTH, WRAPPED_WIDTH)
}

/// Whether `next` continues the sentence `line` left open.
fn continues(line: &str, next: &str, width: usize) -> bool {
    !is_fixed(next)
        && !is_match(&ENUMERATION, next)
        && !is_match(&OPENER, next)
        && !ends_sentence(line)
        && !line.ends_with('-')
        && line.chars().count() >= width
}

/// A line that is never joined to another one.
fn is_fixed(line: &str) -> bool {
    line.trim().is_empty()
        || line.starts_with('|')
        || is_match(&HEADING_LINE, line)
        || is_match(&PAGE_NUMBER, line)
        || is_capitals(line)
}

/// A line in capitals is a title or a heading. It needs two letters, so « I » or « A. » is not read as one.
fn is_capitals(line: &str) -> bool {
    let mut letters = 0;
    for c in line.chars().filter(|c| c.is_alphabetic()) {
        if c.is_lowercase() {
            return false;
        }
        letters += 1;
    }
    letters >= 2
}

fn ends_sentence(line: &str) -> bool {
    is_match(&SENTENCE_END, line)
}

/// The end of a line, short enough for a sample to show where it was cut.
fn tail(line: &str) -> String {
    let count = line.chars().count();
    if count <= 40 {
        return line.to_string();
    }
    let rest: String = line.chars().skip(count - 39).collect();
    format!("…{rest}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reflow(text: &str) -> String {
        process(text, &mut Recorder::default())
    }

    #[test]
    fn a_sentence_cut_by_the_page_width_is_joined() {
        let text = "Les limites des provinces et celles de la ville de Kinshasa sont fixées par une loi\norganique.";
        assert_eq!(
            reflow(text),
            "Les limites des provinces et celles de la ville de Kinshasa sont fixées par une loi organique."
        );
    }

    #[test]
    fn a_paragraph_of_several_wrapped_lines_becomes_one_line() {
        let text = concat!(
            "Article 3\n",
            "Les provinces et les entités territoriales décentralisées de la République\n",
            "Démocratique du Congo sont dotées de la personnalité juridique et sont gérées par\n",
            "les organes locaux.\n",
            "Ces entités territoriales décentralisées sont la ville, la commune, le secteur et la\n",
            "chefferie."
        );
        assert_eq!(
            reflow(text),
            concat!(
                "Article 3\n",
                "Les provinces et les entités territoriales décentralisées de la République Démocratique du Congo ",
                "sont dotées de la personnalité juridique et sont gérées par les organes locaux.\n",
                "Ces entités territoriales décentralisées sont la ville, la commune, le secteur et la chefferie."
            )
        );
    }

    #[test]
    fn headings_and_page_numbers_stay_on_their_own_line() {
        let text = "7\nLes limites sont fixées par une loi\norganique.\nArticle 4\nTITRE II\nDES PROVINCES";
        assert_eq!(
            reflow(text),
            "7\nLes limites sont fixées par une loi organique.\nArticle 4\nTITRE II\nDES PROVINCES"
        );
    }

    #[test]
    fn a_chain_without_a_final_punctuation_is_left_alone() {
        let text = "Fait à Kinshasa, le 16 octobre 2002\nJoseph KABILA";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn a_short_title_line_does_not_swallow_the_sentence_after_it() {
        let text = "Portant Code du travail\nL'Assemblée nationale a adopté ;";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn an_enumeration_starts_a_paragraph_and_keeps_its_continuation() {
        let text = "Sont électeurs :\n1° les Congolais âgés de dix-huit ans\nrévolus ;\n2° les Congolais inscrits.";
        assert_eq!(
            reflow(text),
            "Sont électeurs :\n1° les Congolais âgés de dix-huit ans révolus ;\n2° les Congolais inscrits."
        );
    }

    #[test]
    fn list_lines_and_tables_are_not_merged() {
        let text = "- la ville\n- la commune.\n| a | b |\n| c | d |";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn a_hyphen_at_the_end_of_a_line_is_left_alone() {
        let text = "La province du Kasaï-\nOriental est créée.";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn a_court_composition_keeps_one_judge_per_line() {
        let text = concat!(
            "Présents : Monsieur César Apollinaire ONDO MVE, Président de la Cour, siégeant\n",
            "Sabiou MAMANE NAISSA, Juge\n",
            "et Maître Jean Bosco MONBLE, Greffier ;"
        );
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn a_visa_never_continues_the_line_before_it() {
        let text = "Vu la Constitution, spécialement en ses articles 122 et 123 et suivants\nVu la loi n° 08/012 ;";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn each_join_is_counted() {
        let mut rec = Recorder::default();
        process(
            concat!(
                "Les limites des provinces et celles de la ville de Kinshasa sont\n",
                "fixées par une loi organique dont les dispositions précisent le\n",
                "tracé."
            ),
            &mut rec,
        );
        assert_eq!(rec.build().count(Rule::WrappedLines), 2);
    }
}
