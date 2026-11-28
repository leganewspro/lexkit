//! French inflection rules and their exceptions.

use lexkit::inflect::{adjective, feminine, masculine_plural, noun_plural, noun_singular, Error};

fn forms(masculine: &str) -> [String; 4] {
    let f = adjective(masculine).unwrap_or_else(|e| panic!("{e}"));
    [
        f.masculine_singular,
        f.feminine_singular,
        f.masculine_plural,
        f.feminine_plural,
    ]
}

#[test]
fn regular_adjectives_and_participles() {
    assert_eq!(
        forms("adopté"),
        ["adopté", "adoptée", "adoptés", "adoptées"]
    );
    assert_eq!(forms("pris"), ["pris", "prise", "pris", "prises"]);
    assert_eq!(forms("fait"), ["fait", "faite", "faits", "faites"]);
    assert_eq!(
        forms("applicable"),
        ["applicable", "applicable", "applicables", "applicables"]
    );
}

#[test]
fn feminine_endings() {
    for (masculine, feminine_form) in [
        ("relatif", "relative"),
        ("neuf", "neuve"),
        ("cruel", "cruelle"),
        ("pareil", "pareille"),
        ("seul", "seule"),
        ("civil", "civile"),
        ("ancien", "ancienne"),
        ("européen", "européenne"),
        ("bon", "bonne"),
        ("persan", "persane"),
        ("muet", "muette"),
        ("idiot", "idiote"),
        ("premier", "première"),
        ("léger", "légère"),
        ("public", "publique"),
        ("heureux", "heureuse"),
        ("jaloux", "jalouse"),
        ("aigu", "aiguë"),
        ("gris", "grise"),
        ("créateur", "créatrice"),
        ("directeur", "directrice"),
        ("moteur", "motrice"),
        ("menteur", "menteuse"),
        ("supérieur", "supérieure"),
    ] {
        assert_eq!(feminine(masculine).unwrap(), feminine_form, "{masculine}");
    }
}

#[test]
fn feminine_exceptions() {
    for (masculine, feminine_form) in [
        ("beau", "belle"),
        ("nouveau", "nouvelle"),
        ("fou", "folle"),
        ("vieux", "vieille"),
        ("blanc", "blanche"),
        ("sec", "sèche"),
        ("grec", "grecque"),
        ("frais", "fraîche"),
        ("doux", "douce"),
        ("faux", "fausse"),
        ("long", "longue"),
        ("bénin", "bénigne"),
        ("favori", "favorite"),
        ("gentil", "gentille"),
        ("nul", "nulle"),
        ("bref", "brève"),
        ("bas", "basse"),
        ("épais", "épaisse"),
        ("complet", "complète"),
        ("secret", "secrète"),
        ("sot", "sotte"),
        ("paysan", "paysanne"),
        ("dû", "due"),
        ("dissous", "dissoute"),
        ("maître", "maîtresse"),
    ] {
        assert_eq!(feminine(masculine).unwrap(), feminine_form, "{masculine}");
    }
}

#[test]
fn masculine_plurals() {
    for (masculine, plural) in [
        ("légal", "légaux"),
        ("général", "généraux"),
        ("banal", "banals"),
        ("naval", "navals"),
        ("nouveau", "nouveaux"),
        ("bleu", "bleus"),
        ("hébreu", "hébreux"),
        ("heureux", "heureux"),
        ("gris", "gris"),
    ] {
        assert_eq!(masculine_plural(masculine).unwrap(), plural, "{masculine}");
    }
    assert!(matches!(
        masculine_plural("idéal"),
        Err(Error::Ambiguous { .. })
    ));
}

#[test]
fn invariable_adjectives() {
    assert_eq!(forms("cerise"), ["cerise", "cerise", "cerise", "cerise"]);
    assert_eq!(
        forms("standard"),
        ["standard", "standard", "standard", "standard"]
    );
}

#[test]
fn noun_plurals() {
    for (singular, plural) in [
        ("article", "articles"),
        ("tableau", "tableaux"),
        ("feu", "feux"),
        ("vœu", "vœux"),
        ("pneu", "pneus"),
        ("landau", "landaus"),
        ("journal", "journaux"),
        ("tribunal", "tribunaux"),
        ("festival", "festivals"),
        ("bal", "bals"),
        ("travail", "travaux"),
        ("détail", "détails"),
        ("bijou", "bijoux"),
        ("clou", "clous"),
        ("recours", "recours"),
        ("prix", "prix"),
        ("nez", "nez"),
        ("monsieur", "messieurs"),
        ("bonhomme", "bonshommes"),
        ("sous-section", "sous-sections"),
        ("avant-projet", "avant-projets"),
        ("non-lieu", "non-lieux"),
    ] {
        assert_eq!(noun_plural(singular).unwrap(), plural, "{singular}");
    }
}

#[test]
fn nouns_with_two_plurals_or_undecidable_compounds_are_refused() {
    assert!(matches!(noun_plural("ciel"), Err(Error::Ambiguous { .. })));
    assert!(matches!(noun_plural("œil"), Err(Error::Ambiguous { .. })));
    assert!(matches!(noun_plural("décret-loi"), Err(Error::Compound(_))));
    assert!(matches!(noun_plural("Loi"), Err(Error::NotAWord(_))));
}

#[test]
fn noun_singulars() {
    for (plural, singular) in [
        ("articles", "article"),
        ("tableaux", "tableau"),
        ("journaux", "journal"),
        ("tribunaux", "tribunal"),
        ("travaux", "travail"),
        ("noyaux", "noyau"),
        ("feux", "feu"),
        ("milieux", "milieu"),
        ("bijoux", "bijou"),
        ("lois", "loi"),
        ("délais", "délai"),
        ("congolais", "congolais"),
        ("recours", "recours"),
        ("procès", "procès"),
        ("abus", "abus"),
        ("revenus", "revenu"),
        ("messieurs", "monsieur"),
        ("yeux", "œil"),
        ("sous-sections", "sous-section"),
        ("amoureux", "amoureux"),
    ] {
        assert_eq!(noun_singular(plural).unwrap(), singular, "{plural}");
    }
}
