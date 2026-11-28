use lexcite::lexicon::types::{Category, Lexicon};
use lexcite::lexicon::DEFAULT_LEXICON;

#[test]
fn reads_the_longest_title_phrase_and_keeps_the_original_span() {
    let lexicon = Lexicon::load(DEFAULT_LEXICON).unwrap();
    for (title, raw, key) in [
        (
            "Arrêté interministériel n° 012/CAB/MIN-ETAT/UH/AGM/2026 du 19 août 2026",
            "Arrêté interministériel",
            "arrete-interministeriel",
        ),
        (
            "Loi de finances rectificative n°21/028 du 31 décembre 2021 pour l’exercice 2021",
            "Loi",
            "loi",
        ),
        ("Loi de finances n° 21/028", "Loi", "loi"),
        ("Constitution de la RDC", "Constitution", "constitution"),
        (
            "Convention collective nationale",
            "Convention collective",
            "convention-collective",
        ),
        (
            "Protocole additionnel au traité",
            "Protocole additionnel",
            "protocole-additionnel",
        ),
        ("Arrêt de la Cour constitutionnelle", "Arrêt", "arret"),
        ("Décret-loi n° 001", "Décret-loi", "decret-loi"),
        ("Lois de finances rectificatives", "Lois", "loi"),
        ("Arrêté n° 18/16", "Arrêté", "arrete"),
        (
            "ARRÊTÉS MINISTÉRIELS n° 18/16",
            "ARRÊTÉS MINISTÉRIELS",
            "arrete-ministeriel",
        ),
        ("Arre\u{302}te\u{301}", "Arre\u{302}te\u{301}", "arrete"),
    ] {
        let mention = lexicon.title(title, None).unwrap();
        assert_eq!(mention.raw, raw);
        assert_eq!(mention.span, [0, raw.chars().count()]);
        assert_eq!(mention.candidates, [key]);
    }
}

#[test]
fn compound_aliases_and_abbreviations_are_read_in_prose() {
    let lexicon = Lexicon::load(DEFAULT_LEXICON).unwrap();
    for compound in ["Ordonnance-loi", "Ordonnance - loi", "Ordonnance‑loi"] {
        let text = format!("Vu l’{compound} n°011/2012 et l’A.M. n°037/CAB");
        let mentions = lexicon.mentions(&text, None);
        assert_eq!(mentions.len(), 2, "{text}");
        assert_eq!(mentions[0].candidates, ["ordonnance-loi"]);
        assert_eq!(mentions[0].span, [5, 5 + compound.chars().count()]);
        assert_eq!(mentions[0].raw, compound);
        assert_eq!(mentions[1].candidates, ["arrete-ministeriel"]);
        assert_eq!(mentions[1].raw, "A.M.");
    }

    let mentions = lexicon.mentions("Ordonnance, loi", Some(Category::Normatif));
    assert_eq!(mentions.len(), 2);
    assert_eq!(mentions[0].candidates, ["ordonnance"]);
    assert_eq!(mentions[1].candidates, ["loi"]);
}

#[test]
fn context_selects_a_reading_and_the_catalogue_supplies_ancestry() {
    let lexicon = Lexicon::load(DEFAULT_LEXICON).unwrap();
    let generic = lexicon.title("Ordonnance n° 1", None).unwrap();
    assert_eq!(
        generic.candidates,
        ["ordonnance", "ordonnance-juridictionnelle"]
    );
    let judicial = lexicon
        .title("Ordonnance n° 1", Some(Category::Judiciaire))
        .unwrap();
    assert_eq!(judicial.candidates, ["ordonnance-juridictionnelle"]);
    assert!(lexicon
        .title("Ordonnance de référé", Some(Category::Normatif))
        .is_none());
    assert_eq!(
        lexicon.ancestors("convention-collective").unwrap(),
        ["convention"]
    );
    assert_eq!(
        lexicon.ancestors("protocole-additionnel").unwrap(),
        ["protocole"]
    );
    assert!(lexicon.ancestors("loi").unwrap().is_empty());
    assert!(lexicon.ancestors("loi-de-finances").is_none());
    assert!(lexicon.ancestors("loi-de-finances-rectificative").is_none());
    assert_eq!(lexicon.ancestors("arrete-ministeriel").unwrap(), ["arrete"]);
    assert!(lexicon.ancestors("ordonnance-loi").unwrap().is_empty());
}

#[test]
fn a_configured_condition_uses_the_reference_rule() {
    let configured = format!(
        "{DEFAULT_LEXICON}\n[[aliases]]\ntype_key = \"loi\"\nforms = [\"L.\"]\nrequires_reference = true\n"
    );
    let lexicon = Lexicon::load(&configured).unwrap();
    assert_ne!(
        lexicon.revision(),
        Lexicon::load(DEFAULT_LEXICON).unwrap().revision()
    );
    assert_eq!(
        lexicon.title("L. n° 11/002", None).unwrap().candidates,
        ["loi"]
    );
    for title in ["L. porte sur", "L. n°", "L. n° absent", "L.\nn° 11/002"] {
        assert!(lexicon.title(title, None).is_none(), "{title}");
    }
}

#[test]
fn an_invalid_bundle_fails_during_loading() {
    for (source, message) in [
        (
            DEFAULT_LEXICON.replacen(
                "key = \"arrete\"",
                "key = \"arrete\"\nparent = \"arrete-ministeriel\"",
                1,
            ),
            "cyclic parent chain",
        ),
        (
            DEFAULT_LEXICON.replacen("parent = \"arrete\"", "parent = \"absent\"", 1),
            "unknown parent",
        ),
        (
            DEFAULT_LEXICON.replace("\"Arrêtés\"]", "\"ARRETE\"]"),
            "duplicate alias",
        ),
        (
            DEFAULT_LEXICON.replace("type_key = \"arrete\"", "type_key = \"absent\""),
            "unknown type",
        ),
        (
            DEFAULT_LEXICON.replace("schema_version = 1", "schema_version = 2"),
            "unsupported lexicon schema",
        ),
    ] {
        let error = Lexicon::load(&source)
            .err()
            .unwrap_or_else(|| panic!("expected lexicon rejection for {message}"));
        assert!(error.to_string().contains(message), "{error}");
    }
}
