//! A qualifier the lexicon does not hold, between an act type and its number.

use lexcite::citation::{scan, Statement};

fn cited(text: &str) -> Vec<(Option<String>, Vec<String>, Option<String>)> {
    scan(text, Statement::Text)
        .into_iter()
        .map(|c| (c.work_type.map(str::to_string), c.numbers, c.date))
        .collect()
}

#[test]
fn one_unknown_qualifier_keeps_the_number_and_day() {
    for text in [
        "Vu l'ordonnance procédurale n° 22/008 du 25 février 2022.",
        "Vu l'arrêté ministériel exceptionnel n° 22/008 du 25 février 2022.",
        "Vu la convention collective provisoire n° 22/008 du 25 février 2022.",
    ] {
        let c = cited(text);
        assert_eq!(c.len(), 1, "{text}");
        assert_eq!(c[0].1, vec!["22/008".to_string()], "{text}");
        assert_eq!(c[0].2.as_deref(), Some("2022-02-25"), "{text}");
    }
}

#[test]
fn two_unknown_qualifiers_are_skipped() {
    let c = cited("Vu la loi transitoire supplémentaire n° 22/008 du 25 février 2022.");
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].1, vec!["22/008".to_string()]);
}

#[test]
fn the_number_of_another_act_is_not_taken() {
    for text in [
        "Vu le décret pris en application de la loi n° 22/008 du 25 février 2022.",
        "Vu le décret et la loi n° 22/008 du 25 février 2022.",
        "Vu le décret portant loi n° 22/008 du 25 février 2022.",
    ] {
        let c = cited(text);
        assert!(
            c.iter()
                .all(|(ty, n, _)| ty.as_deref() != Some("decret") || n.is_empty()),
            "{text}: {c:?}"
        );
        assert!(
            c.iter()
                .any(|(ty, n, _)| ty.as_deref() == Some("loi") && n == &vec!["22/008".to_string()]),
            "{text}: {c:?}"
        );
    }
}

#[test]
fn three_words_are_not_a_qualifier() {
    let c = cited("Vu l'arrêté du gouverneur provincial n° 22/008 du 25 février 2022.");
    assert!(c
        .iter()
        .all(|(_, n, _)| n.is_empty() || n == &vec!["22/008".to_string()]));
}
