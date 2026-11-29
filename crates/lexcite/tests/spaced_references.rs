//! Administrative numbers written with an internal space (0.10.2).
//!
//! Before 0.10.2 the reader stopped at the space, so the number was truncated
//! and the date that follows was not attached to the act. Titles are taken
//! from the Leganews Pro catalogue.

use lexcite::record::{Record, Sufficiency};
use lexcite::{parse_title, Options};

fn parse(title: &str) -> Record {
    parse_title(title, &Options::default())
}

fn first_reference(rec: &Record) -> String {
    rec.acts[0].references[0].m.raw.clone().unwrap()
}

fn check(title: &str, reference: &str, iso: &str) {
    let r = parse(title);
    assert_eq!(first_reference(&r), reference, "reference of {title}");
    assert_eq!(r.acts[0].date.iso.as_deref(), Some(iso), "date of {title}");
    assert_eq!(
        r.identity.sufficiency,
        Sufficiency::Sufficient,
        "status of {title}"
    );
}

#[test]
fn space_after_the_serial_number() {
    check(
        "Arrêté ministériel n°034 CAB/MIN.FIN/2022 du 17 novembre 2022 portant fixation des mesures de contrôle",
        "034 CAB/MIN.FIN/2022",
        "2022-11-17",
    );
    check(
        "Arrêté ministériel n° 028 CAB-MIN/RHE/OMM /2022 du 06 juillet 2022 portant règlementation des activités",
        "028 CAB-MIN/RHE/OMM /2022",
        "2022-07-06",
    );
}

#[test]
fn space_inside_the_issuing_office() {
    check(
        "Arrêté ministériel n°25/CAB/VPM/MININTER SEDECAC/SLBJ/050/2024 du 13 novembre 2024 portant reconnaissance du Chef",
        "25/CAB/VPM/MININTER SEDECAC/SLBJ/050/2024",
        "2024-11-13",
    );
    check(
        "Arrête ministériel n°026/CAB/MIN. COMEXT/2022 du 04 juillet 2022 complétant l'Arrêté ministériel",
        "026/CAB/MIN. COMEXT/2022",
        "2022-07-04",
    );
    check(
        "Arrêté ministériel n°0060/CAB/MIN.ETAT/MIN- UH/2022 du 15 juin 2022 portant création, organisation",
        "0060/CAB/MIN.ETAT/MIN- UH/2022",
        "2022-06-15",
    );
}

#[test]
fn distinct_serials_no_longer_share_a_number() {
    let a = parse("Arrêté ministériel n°25/CAB/VPM/MININTER SEDECAC/SLBJ/050/2024 du 13 novembre 2024 portant reconnaissance");
    let b = parse("Arrêté ministériel n°25/CAB/VPM/MININTER SEDECAC/SLBJ/051/2024 du 13 novembre 2024 portant reconnaissance");
    assert_ne!(first_reference(&a), first_reference(&b));
}

#[test]
fn the_continuation_stops_where_it_should() {
    // A lowercase word, `du` and an unslashed capital word end the number.
    let r = parse("Décret n° 22/002 du 5 janvier 2022 portant création du comité");
    assert_eq!(first_reference(&r), "22/002");
    let r = parse("ARRETE MINISTERIEL N° 001/CAB/MIN/2024 PORTANT CREATION D'UNE COMMISSION");
    assert_eq!(first_reference(&r), "001/CAB/MIN/2024");
    // A run starting with a digit is never absorbed, so a slash date stays a date.
    let r = parse("Arrêté ministériel n° 001/CAB/MIN/FIN/2024 du 06/12/2024");
    assert_eq!(first_reference(&r), "001/CAB/MIN/FIN/2024");
    assert_eq!(r.acts[0].date.iso.as_deref(), Some("2024-12-06"));
}

#[test]
fn comma_separated_numbers_of_a_joint_act_stay_separate() {
    let r = parse("Arrêté interministériel n° CAB/ECO&COM/002/2014, CAB/MIN-ATUHITPR/009/2014 du 29 avril 2014 portant mesures");
    assert_eq!(first_reference(&r), "CAB/ECO&COM/002/2014");
}

#[test]
fn a_glued_du_is_not_part_of_the_number() {
    let r = parse(
        "Arrêté ministériel n° 001 CAB/M-CM/LMO/MIN/2017du 12 juillet 2017 portant réglementation",
    );
    assert_eq!(first_reference(&r), "001 CAB/M-CM/LMO/MIN/2017");
}

#[test]
fn a_slashed_office_code_without_digits_also_continues() {
    check(
        "Arrêté départemental n° CAB/CE/URB. HAB/013/88 du 14 novembre 1988 portant création",
        "CAB/CE/URB. HAB/013/88",
        "1988-11-14",
    );
}
