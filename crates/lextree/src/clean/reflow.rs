//! Joins the lines a converter cut inside a sentence: rule B6.
//!
//! A PDF or a scan keeps the width of its page, so `pdftotext` writes a sentence as several lines. A Working Text
//! reads one paragraph per line, so a line that stops mid-sentence is rejoined with the line that continues it, with
//! one space between them. The step only reads the layout and keeps every word.
//!
//! A line that does not end a sentence is joined to the next one when one of these shows the sentence goes on:
//!
//! - the line is long for this text, as every line of a wrapped paragraph but its last one is. The width is read
//!   from the text itself, so a narrow two-column PDF reflows too;
//! - the line ends with a comma or a word that cannot end a sentence (« à », « de », « la », « leur »);
//! - the next line starts in lowercase, and the line is already the middle of a sentence (it starts in lowercase too)
//!   or a fragment of one or two words. A justified line that a converter spread over one word per line (« le »,
//!   « montant », « de », or « Sociales », « et », « Famille, ») is joined this way;
//! - the line is a fragment of one or two words inside a sentence already open, whatever the case of the next line
//!   (« Travail et la ⏎ Prévoyance ⏎ Sociale »): a sentence does not end on a bare word.
//!
//! The next line must not open a paragraph of its own (« Vu », « Considérant », « Attendu », « Fait à »). A chain of
//! joins is kept only when its last line ends a sentence (`.`, `;`, `:`, `!`, `?`) or comes right before a list or
//! enumeration line, which a clause introduces even when the source lost its colon. A title block, a court's
//! composition or a signature that never ends with punctuation stays as it was.
//!
//! Some lines are never joined, before or after: a blank line, a heading (« Article 3 », « TITRE II »), a line
//! in capitals, a page number, a table line. A page number that sits inside a sentence, between a line that leaves it
//! open and the line that goes on with it, is what a page break left in pasted text: it is removed under D3, the
//! rule that removes page furniture. A list line (`- `, `1. `) or an enumerated line (« 1° », « a) ») starts
//! a new paragraph, but can take its own continuation. A line ending with a hyphen is left alone, since the hyphen
//! may belong to the word (« Kasaï-Oriental »).

use super::{is_match, pattern, Recorder, Rule};

/// A line at least this long, in characters, always reads as wrapped at the page width.
const WRAPPED_WIDTH: usize = 50;

/// The shortest width a narrow text may lower the threshold to.
const NARROWEST_WIDTH: usize = 30;

/// Words that cannot end a French sentence, so a line that stops on one goes on to the next line.
const BINDING_WORDS: [&str; 36] = [
    "à", "au", "aux", "avec", "ce", "ces", "cet", "cette", "dans", "de", "des", "dont", "du", "en",
    "entre", "et", "la", "le", "les", "leur", "leurs", "ni", "ou", "par", "pour", "que", "qui",
    "sa", "sans", "ses", "son", "sous", "sur", "un", "une", "y",
];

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
    r"^\s*(?:-\s|\d+\.\s|\d+\s?°|\d+\)|[a-zA-Z]\)|[ivxIVX]{1,6}\)|[•·▪–—*]\s)"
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
    let mut chain: Vec<usize> = Vec::new();

    for (i, &line) in lines.iter().enumerate() {
        let filled = chain
            .iter()
            .filter(|&&j| !lines[j].trim().is_empty())
            .count();
        // The last line was itself joined to the one before it, so it stands inside an open sentence.
        let inside = filled >= 2;
        let open = chain
            .iter()
            .rev()
            .find(|&&last| !lines[last].trim().is_empty())
            .map(|&last| (lines[last], width));

        if let (Some((last, width)), Some(&next)) = (open, lines.get(i + 1)) {
            if is_match(&PAGE_NUMBER, line) && continues(last, next, width, inside) {
                rec.edit(Rule::PageFurniture, line, "");
                continue;
            }

            // A column or a page ends with a blank line, even inside a sentence. The sentence goes on when the
            // gap interrupts wrapped lines (at least two in the chain) or a line ending on a word a sentence cannot
            // end on, and the line after it starts in lowercase, which no paragraph does. A one-line paragraph, or
            // a line ending with a comma, followed by a gap is otherwise a paragraph the source meant (« Au fond, »).
            // The blank line stays in the chain, so it is written back if the chain is not joined.
            if line.trim().is_empty()
                && !last.ends_with(',')
                && (chain.len() >= 2 || ends_with_binding_word(last))
                && starts_lowercase(next)
                && continues(last, next, width, inside)
            {
                chain.push(i);
                continue;
            }
        }

        if let Some((last, width)) = open {
            if continues(last, line, width, inside) {
                chain.push(i);
                continue;
            }
            // A clause that introduces a list ends where the list starts, even when the source lost its colon.
            let before_list = is_match(&ENUMERATION, line);
            flush(&mut chain, &lines, before_list, &mut out, rec);
        }

        if is_fixed(line) {
            out.push(line.to_string());
        } else {
            chain.push(i);
        }
    }
    flush(&mut chain, &lines, false, &mut out, rec);

    out.join("\n")
}

/// Writes a chain of lines: joined when it ends a sentence or introduces a list, as it was otherwise.
fn flush(
    chain: &mut Vec<usize>,
    lines: &[&str],
    before_list: bool,
    out: &mut Vec<String>,
    rec: &mut Recorder,
) {
    let all: Vec<&str> = chain.iter().map(|&i| lines[i]).collect();
    chain.clear();
    let chain: Vec<&str> = all
        .iter()
        .copied()
        .filter(|line| !line.trim().is_empty())
        .collect();

    if chain.len() > 1 && (before_list || chain.last().is_some_and(|line| ends_sentence(line))) {
        for pair in chain.windows(2) {
            rec.edit(
                Rule::WrappedLines,
                &format!("{}⏎{}", tail(pair[0]), pair[1]),
                &format!("{} {}", tail(pair[0]), pair[1]),
            );
        }
        out.push(chain.join(" "));
    } else {
        out.extend(all.iter().map(|line| (*line).to_string()));
    }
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

/// Whether `next` continues the sentence `line` left open. `inside` says that `line` was itself joined to the line
/// before it.
fn continues(line: &str, next: &str, width: usize, inside: bool) -> bool {
    if is_fixed(next)
        || is_match(&ENUMERATION, next)
        || is_match(&OPENER, next)
        || ends_sentence(line)
        || line.ends_with('-')
    {
        return false;
    }

    line.chars().count() >= width
        || line.ends_with(',')
        || ends_with_binding_word(line)
        || (starts_lowercase(next) && (starts_lowercase(line) || is_fragment(line)))
        || (inside && is_fragment(line))
}

/// A line of one or two words, which a converter leaves when it spreads a justified line one word per line.
fn is_fragment(line: &str) -> bool {
    line.split_whitespace().count() <= 2
}

fn starts_lowercase(text: &str) -> bool {
    text.chars().next().is_some_and(char::is_lowercase)
}

/// Whether the last word of the line, after any elision (« l' », « d' »), is one a sentence cannot end on.
fn ends_with_binding_word(line: &str) -> bool {
    let word = line
        .rsplit(|c: char| c.is_whitespace() || c == '\'' || c == '’')
        .next()
        .unwrap_or("")
        .to_lowercase();

    BINDING_WORDS.contains(&word.as_str())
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
    fn a_narrow_column_and_a_justified_line_spread_word_by_word_are_joined() {
        let text = concat!(
            "Article 1er :\n",
            "Le présent Code est applicable à\n",
            "tous les travailleurs et à tous les\n",
            "employeurs, y compris ceux des\n",
            "entreprises publiques exerçant leur\n",
            "activité professionnelle sur l'étendue de\n",
            "la République Démocratique du Congo,\n",
            "quels que soient la race, le sexe, l'état\n",
            "civil, la religion, l'opinion politique,\n",
            "l'ascendance nationale, l'origine sociale\n",
            "et la nationalité des parties, la nature des\n",
            "prestations,\n",
            "le\n",
            "montant\n",
            "de\n",
            "la\n",
            "rémunération ou le lieu de conclusion\n",
            "du contrat, dès lors que ce dernier\n",
            "s'exécute en République Démocratique\n",
            "du Congo."
        );
        assert_eq!(
            reflow(text),
            concat!(
                "Article 1er :\n",
                "Le présent Code est applicable à tous les travailleurs et à tous les employeurs, y compris ceux des ",
                "entreprises publiques exerçant leur activité professionnelle sur l'étendue de la République ",
                "Démocratique du Congo, quels que soient la race, le sexe, l'état civil, la religion, l'opinion ",
                "politique, l'ascendance nationale, l'origine sociale et la nationalité des parties, la nature des ",
                "prestations, le montant de la rémunération ou le lieu de conclusion du contrat, dès lors que ce ",
                "dernier s'exécute en République Démocratique du Congo."
            )
        );
    }

    #[test]
    fn a_page_number_inside_a_sentence_is_removed() {
        let text = "des enfants en vue de leur\n7\nutilisation dans des conflits armés ;";
        assert_eq!(
            reflow(text),
            "des enfants en vue de leur utilisation dans des conflits armés ;"
        );
    }

    #[test]
    fn a_page_number_between_two_sentences_stays() {
        let text = "Le texte est adopté.\n7\nLe texte suivant.";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn a_page_that_switches_from_one_to_two_columns_reflows_each_part() {
        let text = concat!(
            "LOI N° 15/2004 PORTANT CODE DU TRAVAIL\n",
            "Le présent Code règle les rapports entre employeurs et travailleurs sur toute l'étendue\n",
            "du territoire national, dans les conditions fixées ci-après.\n",
            "Article 1er\n",
            "Le présent Code est applicable à\n",
            "tous les travailleurs et à tous les\n",
            "employeurs exerçant leur activité.\n",
            "Article 2\n",
            "Le travail forcé est interdit sous\n",
            "\n",
            "toutes ses formes et en tout lieu.\n",
            "Article 3"
        );
        assert_eq!(
            reflow(text),
            concat!(
                "LOI N° 15/2004 PORTANT CODE DU TRAVAIL\n",
                "Le présent Code règle les rapports entre employeurs et travailleurs sur toute l'étendue du ",
                "territoire national, dans les conditions fixées ci-après.\n",
                "Article 1er\n",
                "Le présent Code est applicable à tous les travailleurs et à tous les employeurs exerçant leur activité.\n",
                "Article 2\n",
                "Le travail forcé est interdit sous toutes ses formes et en tout lieu.\n",
                "Article 3"
            )
        );
    }

    #[test]
    fn a_one_line_paragraph_before_a_gap_stays_a_paragraph() {
        let text = "Au fond,\n\nannule le jugement attaqué pour violation de la loi ;";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn a_blank_line_before_a_capital_still_ends_the_paragraph() {
        let text = "Le texte est adopté par\n\nLe Président de la République";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn a_capitalized_word_left_alone_by_a_justified_line_is_joined() {
        let text = concat!(
            "Un arrêté interministériel, pris par\n",
            "les Ministres ayant dans leurs\n",
            "attributions respectivement le Travail et\n",
            "la Prévoyance Sociale et les Affaires\n",
            "Sociales\n",
            "et\n",
            "Famille,\n",
            "détermine\n",
            "l'organisation et le fonctionnement du\n",
            "Comité National de lutte contre les pires\n",
            "formes de travail des enfants."
        );
        assert_eq!(
            reflow(text),
            concat!(
                "Un arrêté interministériel, pris par les Ministres ayant dans leurs attributions respectivement le ",
                "Travail et la Prévoyance Sociale et les Affaires Sociales et Famille, détermine l'organisation et le ",
                "fonctionnement du Comité National de lutte contre les pires formes de travail des enfants."
            )
        );
    }

    #[test]
    fn a_fragment_inside_a_sentence_goes_on_to_a_capitalized_line() {
        let text = concat!(
            "modalités fixées par arrêté du Ministre\n",
            "ayant le Travail et la\n",
            "Prévoyance\n",
            "Sociale dans ses attributions."
        );
        assert_eq!(
            reflow(text),
            "modalités fixées par arrêté du Ministre ayant le Travail et la Prévoyance Sociale dans ses attributions."
        );
    }

    #[test]
    fn a_name_opening_a_signature_is_not_a_fragment_inside_a_sentence() {
        let text = "Fait à Kinshasa, le 16 octobre 2002\nJoseph KABILA\nPrésident de la République";
        assert_eq!(reflow(text), text);
    }

    #[test]
    fn a_clause_introducing_a_list_is_joined_without_its_colon() {
        let text = concat!(
            "déterminent par branche d'activité\n",
            "économique\n",
            "et\n",
            "par\n",
            "catégorie\n",
            "professionnelle, s'il y a lieu\n",
            "a) les modalités d'application de l'article précédent ;"
        );
        assert_eq!(
            reflow(text),
            concat!(
                "déterminent par branche d'activité économique et par catégorie professionnelle, s'il y a lieu\n",
                "a) les modalités d'application de l'article précédent ;"
            )
        );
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
