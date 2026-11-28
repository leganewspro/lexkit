use lexcite::lexicon::types::TypeCatalogue;
use lexcite::lexicon::WorkKind;
use lexcite::lexicon::DEFAULT_LEXICON;

#[test]
fn reads_the_longest_title_phrase_and_keeps_the_original_span() {
    let lexicon = TypeCatalogue::load(DEFAULT_LEXICON).unwrap();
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
        assert_eq!(mention.m.raw, raw);
        assert_eq!(mention.m.span, [0, raw.chars().count()]);
        assert_eq!(mention.reading.candidates, [key]);
    }
}

#[test]
fn compound_aliases_and_abbreviations_are_read_in_prose() {
    let lexicon = TypeCatalogue::load(DEFAULT_LEXICON).unwrap();
    for compound in ["Ordonnance-loi", "Ordonnance - loi", "Ordonnance‑loi"] {
        let text = format!("Vu l’{compound} n°011/2012 et l’A.M. n°037/CAB");
        let mentions = lexicon.mentions(&text, None);
        assert_eq!(mentions.len(), 2, "{text}");
        assert_eq!(mentions[0].reading.candidates, ["ordonnance-loi"]);
        assert_eq!(mentions[0].m.span, [5, 5 + compound.chars().count()]);
        assert_eq!(mentions[0].m.raw, compound);
        assert_eq!(mentions[1].reading.candidates, ["arrete-ministeriel"]);
        assert_eq!(mentions[1].m.raw, "A.M.");
    }

    let mentions = lexicon.mentions("Ordonnance, loi", Some(WorkKind::NormativeAct));
    assert_eq!(mentions.len(), 2);
    assert_eq!(mentions[0].reading.candidates, ["ordonnance"]);
    assert_eq!(mentions[1].reading.candidates, ["loi"]);
}

#[test]
fn context_selects_a_reading_and_the_catalogue_supplies_ancestry() {
    let lexicon = TypeCatalogue::load(DEFAULT_LEXICON).unwrap();
    let generic = lexicon.title("Ordonnance n° 1", None).unwrap();
    assert_eq!(
        generic.reading.candidates,
        ["ordonnance", "ordonnance-juridictionnelle"]
    );
    let judicial = lexicon
        .title("Ordonnance n° 1", Some(WorkKind::CaseLaw))
        .unwrap();
    assert_eq!(judicial.reading.candidates, ["ordonnance-juridictionnelle"]);
    assert!(lexicon
        .title("Ordonnance de référé", Some(WorkKind::NormativeAct))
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
    // Finance laws are Work Types of the catalogue, but a title still reads « Loi ».
    assert_eq!(lexicon.ancestors("loi-de-finances").unwrap(), ["loi"]);
    assert_eq!(
        lexicon.ancestors("loi-de-finances-rectificative").unwrap(),
        ["loi-de-finances", "loi"]
    );
    assert_eq!(lexicon.ancestors("arrete-ministeriel").unwrap(), ["arrete"]);
    assert!(lexicon.ancestors("ordonnance-loi").unwrap().is_empty());
}

#[test]
fn a_configured_condition_uses_the_reference_rule() {
    let configured = format!(
        "{DEFAULT_LEXICON}\n[[aliases]]\ntype_key = \"loi\"\nforms = [\"L.\"]\nrequires_reference = true\n"
    );
    let lexicon = TypeCatalogue::load(&configured).unwrap();
    assert_ne!(
        lexicon.revision(),
        TypeCatalogue::load(DEFAULT_LEXICON).unwrap().revision()
    );
    assert_eq!(
        lexicon
            .title("L. n° 11/002", None)
            .unwrap()
            .reading
            .candidates,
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
            DEFAULT_LEXICON.replace("schema_version = 2", "schema_version = 1"),
            "unsupported lexicon schema",
        ),
    ] {
        let error = TypeCatalogue::load(&source)
            .err()
            .unwrap_or_else(|| panic!("expected lexicon rejection for {message}"));
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn reads_parliamentary_foreign_community_and_procedural_forms() {
    let lexicon = TypeCatalogue::load(DEFAULT_LEXICON).unwrap();
    for (title, raw, key) in [
        (
            "Arrêté royal du 12 mars 1999",
            "Arrêté royal",
            "arrete-royal",
        ),
        (
            "Loi spéciale de réformes institutionnelles",
            "Loi spéciale",
            "loi-speciale",
        ),
        (
            "Projet de loi portant code minier",
            "Projet de loi",
            "projet-de-loi",
        ),
        (
            "Question écrite n° 123",
            "Question écrite",
            "question-ecrite",
        ),
        (
            "Acte additionnel n° 01/2003",
            "Acte additionnel",
            "acte-additionnel",
        ),
        (
            "Règlement délégué n° 2019/980",
            "Règlement délégué",
            "reglement-delegue",
        ),
        (
            "Exequatur de la sentence arbitrale",
            "Exequatur",
            "exequatur",
        ),
        (
            "Ordonnance d’injonction de payer n° 4",
            "Ordonnance d’injonction de payer",
            "ordonnance-d-injonction-de-payer",
        ),
        (
            "Citation directe du 3 mai 2010",
            "Citation directe",
            "citation",
        ),
        (
            "Note de service n° 12",
            "Note de service",
            "note-de-service",
        ),
        (
            "Certificat d’enregistrement Vol. A 12",
            "Certificat d’enregistrement",
            "certificat-d-enregistrement",
        ),
    ] {
        let mention = lexicon.title(title, None).unwrap();
        assert_eq!(mention.m.raw, raw);
        assert_eq!(mention.reading.candidates, [key]);
    }
}

#[test]
fn a_common_word_names_an_act_only_before_a_number() {
    let lexicon = TypeCatalogue::load(DEFAULT_LEXICON).unwrap();
    for prose in [
        "Décret sur le concordat préventif à la faillite",
        "inconstitutionnalité de l'interpellation du requérant",
        "par rapport à la loi",
        "donner décharge au comptable",
    ] {
        let found: Vec<_> = lexicon
            .mentions(prose, None)
            .into_iter()
            .flat_map(|m| m.reading.candidates)
            .collect();
        for key in ["concordat", "interpellation", "rapport", "decharge"] {
            assert!(!found.contains(&key), "{prose:?} reads {key}");
        }
    }
    let mention = lexicon
        .title("Rapport n° 3 de la commission", None)
        .unwrap();
    assert_eq!(mention.reading.candidates, ["rapport"]);
}
