//! The inflection rules the build applies to `words.toml`.

#[path = "../build/inflection.rs"]
mod inflection;

use inflection::{forms, Entry};

fn expand(entry: &str) -> Result<Vec<String>, String> {
    #[derive(serde::Deserialize)]
    struct One {
        entry: Entry,
    }
    let one: One = toml::from_str(&format!("entry = {entry}")).expect("entry syntax");
    forms(&one.entry)
}

fn ok(entry: &str) -> Vec<String> {
    expand(entry).unwrap_or_else(|e| panic!("{entry}: {e}"))
}

#[test]
fn a_present_participle_follows_the_verb_spelling() {
    for (verb, participle) in [
        ("porter", "portant"),
        ("remplacer", "remplaçant"),
        ("abroger", "abrogeant"),
        ("établir", "établissant"),
        ("reconnaître", "reconnaissant"),
        ("interdire", "interdisant"),
    ] {
        assert_eq!(
            ok(&format!(
                r#"{{ verb = "{verb}", form = "present_participle" }}"#
            )),
            [participle]
        );
    }
}

#[test]
fn a_past_participle_stands_for_its_four_forms() {
    assert_eq!(
        ok(r#"{ verb = "adopter", form = "past_participle" }"#),
        ["adopté", "adoptée", "adoptés", "adoptées"]
    );
    assert_eq!(
        ok(r#"{ verb = "prendre", form = "past_participle" }"#),
        ["pris", "prise", "prises"]
    );
    assert_eq!(
        ok(r#"{ verb = "ouvrir", form = "past_participle" }"#),
        ["ouvert", "ouverte", "ouverts", "ouvertes"]
    );
}

#[test]
fn a_verb_the_conjugator_does_not_know_fails_the_build() {
    assert!(expand(r#"{ verb = "dissoudre", form = "past_participle" }"#).is_err());
}

#[test]
fn a_regular_adjective_takes_its_own_feminine_and_plural() {
    assert_eq!(
        ok(r#"{ adjective = "relatif" }"#),
        ["relatif", "relative", "relatifs", "relatives"]
    );
    assert_eq!(
        ok(r#"{ adjective = "tel" }"#),
        ["tel", "telle", "tels", "telles"]
    );
    assert_eq!(
        ok(r#"{ adjective = "applicable" }"#),
        ["applicable", "applicables"]
    );
}

#[test]
fn irregular_adjectives_and_nouns_follow_their_exceptions() {
    assert_eq!(
        ok(r#"{ adjective = "public" }"#),
        ["public", "publique", "publics", "publiques"]
    );
    assert_eq!(
        ok(r#"{ adjective = "général" }"#),
        ["général", "générale", "généraux", "générales"]
    );
    assert_eq!(ok(r#"{ noun = "journal" }"#), ["journal", "journaux"]);
    assert_eq!(ok(r#"{ noun = "tableau" }"#), ["tableau", "tableaux"]);
    assert_eq!(ok(r#"{ noun = "article" }"#), ["article", "articles"]);
}

#[test]
fn an_undecidable_word_states_its_forms() {
    assert!(expand(r#"{ adjective = "idéal" }"#).is_err());
    assert!(expand(r#"{ noun = "décret-loi" }"#).is_err());
    assert_eq!(
        ok(r#"{ adjective = "idéal", plural = "idéaux" }"#),
        ["idéal", "idéale", "idéaux", "idéales"]
    );
    assert_eq!(
        ok(r#"{ noun = "décret-loi", plural = "décrets-lois" }"#),
        ["décret-loi", "décrets-lois"]
    );
}

#[test]
fn a_stated_form_overrides_the_rules() {
    assert_eq!(ok(r#"{ noun = "al", plural = "als" }"#), ["al", "als"]);
}

#[test]
fn a_plain_string_is_a_form() {
    assert_eq!(ok(r#""sur""#), ["sur"]);
}
