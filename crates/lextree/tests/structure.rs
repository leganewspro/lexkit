use lextree::clean::clean;
use lextree::structure::{apply, ApplyError, Content, Unit};
use lextree::toc::{extract, Anchor, Entry};
use lextree::unit::UnitKind::*;

fn read_unit(unit: &Unit<'_>, text: &mut String) {
    if let Some(heading) = unit.heading {
        text.push_str(&heading.quote);
    }
    for block in &unit.content {
        match block {
            Content::Text { text: passage } => text.push_str(passage),
            Content::Unit { unit } => read_unit(unit, text),
        }
    }
}

#[test]
fn extracts_the_french_unit_vocabulary_and_keeps_the_signature_at_the_root() {
    let text = concat!(
        "Loi portant dispositions générales\n",
        "Préambule\nVu la Constitution;\n",
        "Livre Trois\n",
        "Partie première\n",
        "Titre Ier\n",
        "Chapitre II : Des autorités\n",
        "Section unique\n",
        "Sous-section II\n",
        "§ 1er : Champ d’application\n",
        "ART. 12 bis : Le ministre fixe les modalités.\n",
        "Alinéa premier\n",
        "Point a) Des demandes\n",
        "Fait à Kinshasa, le 1er avril 2010.\nAuteur\n",
        "[ANNEXES - I à XI]\n",
        "Article premier. Suite.\n",
    );
    let toc = extract(text);
    let units: Vec<_> = toc
        .entries
        .iter()
        .map(|entry| (entry.kind, entry.depth, entry.number.as_deref()))
        .collect();
    assert_eq!(
        units,
        [
            (Preamble, 1, None),
            (Book, 1, Some("Trois")),
            (Part, 2, Some("première")),
            (Title, 3, Some("Ier")),
            (Chapter, 4, Some("II")),
            (Section, 5, Some("unique")),
            (Subsection, 6, Some("II")),
            (Paragraph, 7, Some("1er")),
            (Article, 8, Some("12 bis")),
            (Alinea, 9, Some("premier")),
            (Point, 10, Some("a")),
            (Body, 0, None),
            (Annex, 1, None),
            (Article, 2, Some("premier")),
        ]
    );
    assert_eq!(toc.entries[4].title.as_deref(), Some("Des autorités"));
    assert_eq!(toc.entries[8].anchor.quote, "ART. 12 bis :");

    let body = apply(text, &toc).unwrap();
    assert!(matches!(
        body.content[3],
        Content::Text { text } if text.starts_with("Fait à Kinshasa")
    ));
    let mut reconstructed = String::new();
    read_unit(&body, &mut reconstructed);
    assert_eq!(reconstructed, text);
}

#[test]
fn a_paragraphe_groups_the_articles_that_follow_it() {
    let text = concat!(
        "Section II : DES ATTEINTES A LA SURETE INTERIEURE DE L'ETAT\n",
        "Paragraphe 1 : Des attentats et complots contre le Chef de l'Etat.\n",
        "Article 193 : L'attentat contre la vie du Chef de l'Etat sera puni de mort.\n",
        "Article 194 : Le complot contre la vie du Chef de l'Etat sera puni.\n",
        "Paragraphe 2 : Des attentats contre l'autorité de l'Etat.\n",
        "Article 195 : L'attentat sera puni.\n",
    );
    let toc = extract(text);
    let units: Vec<_> = toc
        .entries
        .iter()
        .map(|entry| (entry.kind, entry.depth, entry.number.as_deref()))
        .collect();
    assert_eq!(
        units,
        [
            (Section, 1, Some("II")),
            (Paragraph, 2, Some("1")),
            (Article, 3, Some("193")),
            (Article, 3, Some("194")),
            (Paragraph, 2, Some("2")),
            (Article, 3, Some("195")),
        ]
    );

    let body = apply(text, &toc).unwrap();
    let Content::Unit { unit: section } = &body.content[0] else {
        panic!("the section opens the text");
    };
    let paragraphs: Vec<_> = section
        .content
        .iter()
        .filter_map(|block| match block {
            Content::Unit { unit } => Some(
                unit.content
                    .iter()
                    .filter(|block| matches!(block, Content::Unit { unit } if unit.kind == Article))
                    .count(),
            ),
            Content::Text { .. } => None,
        })
        .collect();
    assert_eq!(paragraphs, [2, 1]);
}

#[test]
fn reads_paragraph_signs_ordinal_words_lettered_articles_and_article_titles() {
    let text = concat!(
        "LIVRE DEUXIEME\n",
        "DES INFRACTIONS ET DE LEUR REPRESSION\n",
        "EN PARTICULIER\n",
        "§. 4 De l'amende.\n",
        "Article 150 h : L'amende est fixée.\n",
        "La confiscation est prononcée. §5. De la confiscation spéciale.\n",
        "Article 14 a) : La confiscation est prononcée.\n",
        "Article 2 : Définitions\n",
        "Article 3 - Champ d'application\n",
        "Article 4 : Le présent code entre en vigueur.\n",
        "Article 5 : Abrogé\n",
        "Selon l'article 5 §2, rien ne change.\n",
        "Article 6 : Le champ d'application\n",
        "Le présent code s'applique à tous.\n",
    );
    let toc = extract(text);
    let units: Vec<_> = toc
        .entries
        .iter()
        .map(|entry| {
            (
                entry.kind,
                entry.depth,
                entry.number.as_deref(),
                entry.title.as_deref(),
                entry.anchor.line,
            )
        })
        .collect();
    assert_eq!(
        units,
        [
            (
                Book,
                1,
                Some("DEUXIEME"),
                Some("DES INFRACTIONS ET DE LEUR REPRESSION EN PARTICULIER"),
                1
            ),
            (Paragraph, 2, Some("4"), Some("De l'amende."), 4),
            (Article, 3, Some("150 h"), None, 5),
            (
                Paragraph,
                2,
                Some("5"),
                Some("De la confiscation spéciale."),
                6
            ),
            (Article, 3, Some("14 a"), None, 7),
            (Article, 3, Some("2"), Some("Définitions"), 8),
            (Article, 3, Some("3"), Some("Champ d'application"), 9),
            (Article, 3, Some("4"), None, 10),
            (Article, 3, Some("5"), None, 11),
            (Article, 3, Some("6"), Some("Le champ d'application"), 13),
        ]
    );
    assert_eq!(toc.entries[4].anchor.quote, "Article 14 a) :");
    assert_eq!(toc.entries[5].anchor.quote, "Article 2 : Définitions");

    let body = apply(text, &toc).unwrap();
    let mut reconstructed = String::new();
    read_unit(&body, &mut reconstructed);
    assert_eq!(reconstructed, text);
}

#[test]
fn keeps_references_lists_and_tables_as_text() {
    let text = concat!(
        "Article 5 de la présente loi est modifié.\n",
        "Titre I du présent Code\n",
        "Paragraphe 5 est réservé.\n",
        "- Dérogation. Article 2 : Le texte cité.\n",
        "1. Annexe 1 : Un tableau cité.\n",
        "| Article 1. | Article 2. |\n",
        "L’article 4 s’applique.\n",
    );
    let toc = extract(text);
    assert!(toc.entries.is_empty());
    assert_eq!(apply(text, &toc).unwrap().content, [Content::Text { text }]);
}

#[test]
fn edited_toc_controls_the_tree_and_preserves_inline_headings_and_line_endings() {
    let text = "Chapitre I\r\nÉnoncé. Article 1. Même ligne. Article 2 : Suite.\r\nClôture.\r\n";
    let mut toc = extract(text);
    assert_eq!(toc, extract(text));
    assert_eq!(toc.entries.len(), 3);
    assert_eq!(toc.entries[1].anchor.column, 9);
    assert_eq!(toc.entries[2].anchor.column, 32);

    toc.entries.remove(1);
    toc.entries[1].depth = 1;
    toc.entries[1].title = Some("Titre éditorial".to_owned());
    toc.entries.push(Entry {
        kind: Body,
        depth: 0,
        number: None,
        title: None,
        anchor: Anchor {
            line: 3,
            column: 1,
            quote: "Clôture.".to_owned(),
        },
    });

    let body = apply(text, &toc).unwrap();
    let [Content::Unit { unit: chapter }, Content::Unit { unit: article }, Content::Text { text: closing }] =
        body.content.as_slice()
    else {
        panic!("expected two sibling units followed by closing text");
    };
    assert!(matches!(
        chapter.content.as_slice(),
        [Content::Text { text }] if text.contains("Article 1.")
    ));
    assert_eq!(article.title, Some("Titre éditorial"));
    assert_eq!(*closing, "Clôture.\r\n");
    let mut reconstructed = String::new();
    read_unit(&body, &mut reconstructed);
    assert_eq!(reconstructed, text);
}

#[test]
fn rejects_stale_or_invalid_review_edits() {
    let text = "Chapitre I\nArticle 1.\nArticle 2.\n";
    let toc = extract(text);
    assert_eq!(
        apply("Chapitre II\nArticle 1.\nArticle 2.\n", &toc),
        Err(ApplyError::SourceChanged)
    );

    let mut edited = toc.clone();
    edited.schema_version += 1;
    assert_eq!(
        apply(text, &edited),
        Err(ApplyError::SchemaVersion(toc.schema_version + 1))
    );

    let mut edited = toc.clone();
    edited.entries[1].anchor.quote = "Article 7.".to_owned();
    assert!(matches!(
        apply(text, &edited),
        Err(ApplyError::InvalidEntry { index: 2, .. })
    ));

    let mut edited = toc.clone();
    edited.entries[2].anchor = toc.entries[1].anchor.clone();
    assert!(matches!(
        apply(text, &edited),
        Err(ApplyError::InvalidEntry { index: 3, .. })
    ));

    let mut edited = toc.clone();
    edited.entries.swap(1, 2);
    assert!(matches!(
        apply(text, &edited),
        Err(ApplyError::InvalidEntry { index: 3, .. })
    ));

    let mut edited = toc;
    edited.entries[2].depth = 3;
    assert!(matches!(
        apply(text, &edited),
        Err(ApplyError::InvalidEntry { index: 3, .. })
    ));
}

#[test]
fn structures_a_real_budget_act_through_cleanup_and_recovers_every_byte() {
    let text = clean(include_str!(
        "fixtures/legislation/01A0024B27C8736DB8D78BE9A3138D76.md"
    ))
    .text;
    let toc = extract(&text);
    let articles: Vec<_> = toc
        .entries
        .iter()
        .filter(|entry| entry.kind == Article)
        .map(|entry| entry.number.as_deref().unwrap())
        .collect();
    assert_eq!(
        articles,
        [
            "1er", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15",
            "16", "17"
        ]
    );
    assert_eq!(
        toc.entries
            .iter()
            .filter(|entry| entry.kind == Title)
            .count(),
        4
    );
    let body = apply(&text, &toc).unwrap();
    let mut reconstructed = String::new();
    read_unit(&body, &mut reconstructed);
    assert_eq!(reconstructed, text);
}

#[test]
fn reads_a_division_title_cut_over_several_lines_without_changing_the_text() {
    let text = concat!(
        "Chapitre VI:\n",
        "\n",
        "DE LA RESILIATION DU\n",
        "\n",
        "CONTRAT\n",
        "\n",
        "Section I : De la résiliation\n",
        "Article 61 : Le contrat prend fin.\n",
        "Chapitre VII\n",
        "Des dispositions finales\n",
        "Article 62 : Le texte entre en vigueur.\n",
        "Chapitre VIII :\n",
        "Le présent chapitre s’applique aux travailleurs.\n",
    );
    let toc = extract(text);
    let headings: Vec<_> = toc
        .entries
        .iter()
        .map(|entry| (entry.kind, entry.anchor.line, entry.title.as_deref()))
        .collect();
    assert_eq!(
        headings,
        [
            (Chapter, 1, Some("DE LA RESILIATION DU CONTRAT")),
            (Section, 7, Some("De la résiliation")),
            (Article, 8, None),
            (Chapter, 9, Some("Des dispositions finales")),
            (Article, 11, None),
            (Chapter, 12, None),
        ]
    );
    assert_eq!(
        toc.entries[0].anchor.quote,
        "Chapitre VI:\n\nDE LA RESILIATION DU\n\nCONTRAT"
    );

    let body = apply(text, &toc).unwrap();
    let mut reconstructed = String::new();
    read_unit(&body, &mut reconstructed);
    assert_eq!(reconstructed, text);
}

#[test]
fn continues_a_title_in_capitals_started_on_the_heading_line() {
    let text = "TITRE I : DES DISPOSITIONS\n\nGENERALES\n\nArticle 1er : Objet.\nTITRE II : DES ORGANES\nLe présent titre.\n";
    let toc = extract(text);
    let titles: Vec<_> = toc
        .entries
        .iter()
        .map(|entry| entry.title.as_deref())
        .collect();
    assert_eq!(
        titles,
        [
            Some("DES DISPOSITIONS GENERALES"),
            None,
            Some("DES ORGANES")
        ]
    );
    assert_eq!(
        toc.entries[0].anchor.quote,
        "TITRE I : DES DISPOSITIONS\n\nGENERALES"
    );

    let body = apply(text, &toc).unwrap();
    let mut reconstructed = String::new();
    read_unit(&body, &mut reconstructed);
    assert_eq!(reconstructed, text);
}
