//! Edge cases from Annotation Specification v1, section 6.
//!
//! EC01-EC08 are complete titles with gold records in
//! `tests/data/edge_cases.v1.jsonl`; `gold_records_match` compares the
//! identity-bearing fields of each. EC09-EC20 use the fragments quoted in the
//! spec, completed only where needed to form a title.

use lexcite::lexicon::IdentityFamily;
use lexcite::record::{
    AppliesTo, Flag, IdentityField, PartyRole, Record, ReferenceKind, Role, Scheme, Status,
    Sufficiency,
};
use lexcite::{normalize, parse_title, Options};
use serde_json::Value;

fn parse(title: &str) -> Record {
    parse_title(title, &Options::default())
}

fn raws(rec: &Record, act: usize) -> Vec<String> {
    rec.acts[act]
        .references
        .iter()
        .map(|r| r.m.raw.clone().unwrap())
        .collect()
}

fn iso(rec: &Record, act: usize) -> Option<String> {
    rec.acts[act].date.iso.clone()
}

fn subject(rec: &Record) -> (String, AppliesTo) {
    let s = rec.subject_clause.as_ref().expect("subject");
    (s.m.raw.clone().unwrap(), s.applies_to)
}

fn sorted(flags: Vec<Flag>) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = flags.into_iter().map(Flag::as_str).collect();
    v.sort();
    v
}

/// The fields `scripts/compare.py` scores, read from a JSON record.
fn scored(r: &Value) -> Value {
    let mention = |m: &Value| serde_json::json!([m["span"], m["status"]]);
    let acts: Vec<Value> = r["acts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let mut rel: Vec<Value> = a["relations"].as_array().cloned().unwrap_or_default();
            rel.sort_by_key(|v| v.to_string());
            serde_json::json!({
                "role": a["role"],
                "relations": rel,
                "relation_span": a.get("relation_span").cloned().unwrap_or(Value::Null),
                "type": [a["document_type"]["value"], mention(&a["document_type"])],
                "date": [a["date"]["iso"], mention(&a["date"])],
                "refs": a["references"].as_array().unwrap().iter().map(|x| serde_json::json!([
                    mention(x), x["canonical"], x["kind"], x["scheme"],
                    x.get("date").map(|d| d["iso"].clone()).unwrap_or(Value::Null)
                ])).collect::<Vec<_>>(),
            })
        })
        .collect();
    let mut flags: Vec<Value> = r["flags"].as_array().unwrap().clone();
    flags.sort_by_key(|v| v.to_string());
    let mut basis: Vec<Value> = r["identity"]["basis"].as_array().unwrap().clone();
    basis.sort_by_key(|v| v.to_string());
    let subject = r.get("subject").cloned().unwrap_or(Value::Null);
    serde_json::json!({
        "family": r["family"],
        "jurisdiction": r["jurisdiction"]["value"],
        "acts": acts,
        "subject": if subject.is_null() { Value::Null } else { serde_json::json!([mention(&subject), subject["applies_to"]]) },
        "flags": flags,
        "basis": basis,
        "sufficiency": r["identity"]["sufficiency"],
    })
}

#[test]
fn gold_records_match() {
    let gold = include_str!("data/edge_cases.v1.jsonl");
    for line in gold.lines().filter(|l| !l.trim().is_empty()) {
        let g: Value = serde_json::from_str(line).unwrap();
        let rec = parse(g["title"].as_str().unwrap());
        let p = serde_json::to_value(&rec).unwrap();
        assert_eq!(scored(&p), scored(&g), "record {}", g["record_id"]);
    }
}

#[test]
fn ec01_baseline_ordinance() {
    let r = parse("Ordonnance n° 26/136 du 11 septembre 2026 portant institution, organisation et fonctionnement du comité d'organisation du dialogue national pour la paix, la cohésion et la refondation de la République démocratique du Congo");
    assert_eq!(r.family, IdentityFamily::Legislation);
    assert_eq!(r.acts[0].document_type.reading.value, Some("ordonnance"));
    assert_eq!(r.acts[0].references[0].m.span, Some((14, 20)));
    assert_eq!(r.acts[0].references[0].scheme, Scheme::Legislative);
    assert_eq!(iso(&r, 0).as_deref(), Some("2026-09-11"));
    assert!(subject(&r).0.starts_with("institution, organisation"));
    assert_eq!(r.identity.sufficiency, Sufficiency::Sufficient);
    assert!(r.flags.is_empty());
}

#[test]
fn ec02_number_starting_with_letters() {
    let r = parse("Arrêté ministériel N° CAB-M/RHE/ASM/257/2026 du 16 septembre 2026 portant cartographie des sites hydroélectriques en République démocratique du Congo");
    assert_eq!(
        r.acts[0].document_type.reading.value,
        Some("arrete_ministeriel")
    );
    assert_eq!(raws(&r, 0), vec!["CAB-M/RHE/ASM/257/2026"]);
    assert_eq!(r.acts[0].references[0].scheme, Scheme::Administrative);
    assert_eq!(iso(&r, 0).as_deref(), Some("2026-09-16"));
}

#[test]
fn ec03_two_numbers_two_dates() {
    let r = parse("Arrêté interministériel n° 012/CAB/MIN-ETAT/UH/AGM/2026 du 19 août 2026 et n° 023/CAB/MIN/EN/AKM/2026 du 08 septembre 2026 portant numérisation du processus de délivrance de permis de construire en République démocratique du Congo");
    let a = &r.acts[0];
    assert_eq!(a.references.len(), 2);
    assert_eq!(
        a.references[0].date.as_ref().unwrap().iso.as_deref(),
        Some("2026-08-19")
    );
    assert_eq!(
        a.references[1].date.as_ref().unwrap().iso.as_deref(),
        Some("2026-09-08")
    );
    assert_eq!(a.date.m.status, Status::Absent);
    assert_eq!(sorted(r.flags.clone()), vec!["multi_date", "multi_number"]);
    assert_eq!(r.acts.len(), 1, "no related act");
}

#[test]
fn ec04_date_inside_number() {
    let r = parse("Arrêté interministériel n°007/CAB/MIN.AT/JLB/06/2026 et n°085/MIN.FIN/16/06/2026 du 16 juin 2026 portant mise en place de l'Unité de Gestion du Programme multisectoriel de l'initiative intégrée de la Ville durable de Boma, « UGP-Ville durable Boma » en sigle");
    assert_eq!(
        raws(&r, 0),
        vec!["007/CAB/MIN.AT/JLB/06/2026", "085/MIN.FIN/16/06/2026"]
    );
    assert_eq!(iso(&r, 0).as_deref(), Some("2026-06-16"));
    assert!(r.acts[0].references.iter().all(|x| x.date.is_none()));
    assert_eq!(
        sorted(r.flags.clone()),
        vec!["embedded_date_in_number", "multi_number", "sigle_clause"]
    );
    assert!(subject(&r).0.ends_with("en sigle"));
}

#[test]
fn ec05_leading_zeros_and_lowercase() {
    let r = parse("Arrêté interministériel n°0007/CAB/MINETAT/UH/AGM/2026 et n°118/CAB/MIN/AFF.FONC/ONM/jna/2026 du 08 juin 2026 portant réglementation sur les servitudes");
    let c: Vec<_> = r.acts[0]
        .references
        .iter()
        .map(|x| x.canonical.clone().unwrap())
        .collect();
    assert_eq!(
        c,
        vec![
            "0007/CAB/MINETAT/UH/AGM/2026",
            "118/CAB/MIN/AFF.FONC/ONM/JNA/2026"
        ]
    );
    assert_eq!(
        subject(&r),
        (
            "réglementation sur les servitudes".into(),
            AppliesTo::Primary
        )
    );
}

#[test]
fn ec06_amending_law() {
    let r = parse("Loi n° 26/017 du 30 juin 2026 modifiant et complétant la loi n°17/001 du 08 février 2017 fixant les règles applicables à la sous-traitance dans le secteur privé");
    assert_eq!(r.acts.len(), 2);
    assert_eq!(raws(&r, 0), vec!["26/017"]);
    let rel = &r.acts[1];
    assert_eq!(rel.role, Role::Related);
    assert_eq!(rel.spec_relations(), vec!["amends", "completes"]);
    assert_eq!(rel.relation_span, Some((30, 53)));
    assert_eq!(rel.document_type.m.span, Some((57, 60)));
    assert_eq!(raws(&r, 1), vec!["17/001"]);
    assert_eq!(iso(&r, 1).as_deref(), Some("2017-02-08"));
    let s = r.subject_clause.as_ref().unwrap();
    assert_eq!(
        (s.m.span, s.applies_to),
        (Some((96, 160)), AppliesTo::Related)
    );
}

#[test]
fn ec07_withdrawing_act() {
    let r = parse("Arrêté ministériel n° 040/CAB/MIN/EDD-NEC/MNN/PJ/dld/02/2026 du 06 mai 2026 rapportant l'Arrêté ministériel n° 026/CAB/MIN/EDD-NEC/MNN/TBK/BIM/pkm/03/2026 du 16 avril 2026 portant mise en œuvre, encadrement institutionnel, suivi, évaluation et contrôle du programme de gestion des déchets des équipements électriques, et pneumatiques, en sigle PGDEEEP, et portant création du comité de suivi d'évaluation et de contrôle du PGDEEEP");
    assert_eq!(raws(&r, 0), vec!["040/CAB/MIN/EDD-NEC/MNN/PJ/dld/02/2026"]);
    assert_eq!(r.acts[1].spec_relations(), vec!["withdraws"]);
    assert_eq!(r.acts[1].relations[0].relation_type, "repeals");
    assert_eq!(
        r.acts[1].document_type.reading.value,
        Some("arrete_ministeriel")
    );
    assert_eq!(iso(&r, 1).as_deref(), Some("2026-04-16"));
    let (s, applies) = subject(&r);
    assert!(s.starts_with("mise en œuvre") && s.ends_with("du PGDEEEP"));
    assert_eq!(applies, AppliesTo::Related);
}

#[test]
fn ec08_typographic_variant_has_the_same_identity_key_as_ec02() {
    let a = parse("Arrêté ministériel N° CAB-M/RHE/ASM/257/2026 du 16 septembre 2026 portant cartographie des sites hydroélectriques en République démocratique du Congo");
    let b = parse("ARRETE ministeriel n° CAB-M/RHE/ASM/257/2026 du 16 Septembre 2026 portant cartographie des sites hydroelectriques en RDC");
    let (na, nb) = (normalize(&a), normalize(&b));
    assert!(na.key.is_some());
    assert_eq!(na.key, nb.key);
    assert_eq!(na.keys, nb.keys);
    assert_eq!(b.acts[0].document_type.m.status, Status::Clear);
}

#[test]
fn ec09_bare_number_with_suffix() {
    let r =
        parse("Décret 24/08B modifiant le décret 13/056 portant statut des mandataires publics");
    assert_eq!(raws(&r, 0), vec!["24/08B"]);
    assert_eq!(raws(&r, 1), vec!["13/056"]);
    assert_eq!(r.acts[1].spec_relations(), vec!["amends"]);
    assert_eq!(subject(&r).1, AppliesTo::Related);
}

#[test]
fn ec10_title_date_is_used_not_csv_date() {
    let opts = Options {
        csv_date: Some("2000-03-24".into()),
        ..Options::default()
    };
    let r = parse_title("Instruction n° 44 du 24 mars 2020", &opts);
    assert_eq!(iso(&r, 0).as_deref(), Some("2020-03-24"));
    assert_eq!(r.provenance.csv_date.as_deref(), Some("2000-03-24"));
}

#[test]
fn ec11_year_inside_number_is_not_the_date() {
    let r = parse("Arrêté ministériel n° 12/CAB.MIN/TPS/115/2005 du 26 octobre 2005");
    assert_eq!(raws(&r, 0), vec!["12/CAB.MIN/TPS/115/2005"]);
    assert_eq!(iso(&r, 0).as_deref(), Some("2005-10-26"));
}

#[test]
fn ec12_prefix_spacing_and_suffix_variants() {
    for (title, canonical) in [
        ("Décret n°24/003 du 3 mars 2024", "24/003"),
        ("Décret N°002 du 3 mars 2024", "002"),
        ("Décret nº24/020 du 3 mars 2024", "24/020"),
        ("Décret no002 du 3 mars 2024", "002"),
        ("Décret n °21 du 3 mars 2024", "21"),
        (
            "Arrêté ministériel n° 001 /CAB/MIN/2024 du 3 mars 2024",
            "001/CAB/MIN/2024",
        ),
        (
            "Arrêté ministériel n° 189 / CAB/MIN/2024 du 3 mars 2024",
            "189/CAB/MIN/2024",
        ),
        ("Décret n° 23/14b du 3 mars 2024", "23/14B"),
        ("Décret n° 23/14 B du 3 mars 2024", "23/14B"),
        ("Arrêté ministériel n° 083 bis du 3 mars 2024", "083BIS"),
    ] {
        let r = parse(title);
        assert_eq!(
            r.acts[0].references[0].canonical.as_deref(),
            Some(canonical),
            "{title}"
        );
        let raw = r.acts[0].references[0].m.raw.clone().unwrap();
        assert!(
            !raw.starts_with('n') && !raw.starts_with('N'),
            "{title}: span excludes the prefix"
        );
    }
}

#[test]
fn ec13_to_ec15_ocr_suspects_are_not_repaired() {
    for (title, raw) in [
        (
            "Arrêté ministériel N° 03%/CAB/ME/MIN/I&GS/2024 du 12 mars 2024",
            "03%/CAB/ME/MIN/I&GS/2024",
        ),
        (
            "Arrêté ministériel N° 0.13/CAB/MIN/FINANCES/2024 du 12 mars 2024",
            "0.13/CAB/MIN/FINANCES/2024",
        ),
        (
            "Arrêté ministériel N°251CAB/VPM/MININTERSEDECAC/2024 du 12 mars 2024",
            "251CAB/VPM/MININTERSEDECAC/2024",
        ),
    ] {
        let r = parse(title);
        let x = &r.acts[0].references[0];
        assert_eq!(x.m.raw.as_deref(), Some(raw));
        assert_eq!(x.canonical.as_deref(), Some(raw));
        assert_eq!(x.m.status, Status::OcrSuspected);
        assert!(r.has_flag(Flag::MalformedReference));
    }
}

#[test]
fn ec16_ccja_decision_after_parties() {
    let r = parse("CCJA : Société X c/ Société Y, Arrêt n°046/2023 du 09 mars 2023");
    assert_eq!(r.family, IdentityFamily::Judicial);
    assert_eq!(r.legal_order.value, Some("OHADA"));
    assert_eq!(
        r.jurisdiction.as_ref().unwrap().raw.as_deref(),
        Some("CCJA")
    );
    assert_eq!(raws(&r, 0), vec!["046/2023"]);
    assert_eq!(r.acts[0].references[0].scheme, Scheme::Judicial);
    assert_eq!(iso(&r, 0).as_deref(), Some("2023-03-09"));
    let names: Vec<_> = r
        .parties
        .iter()
        .map(|p| (p.m.raw.clone().unwrap(), p.party_role))
        .collect();
    assert_eq!(
        names,
        vec![
            ("Société X".into(), PartyRole::Claimant),
            ("Société Y".into(), PartyRole::Respondent)
        ]
    );
    assert_eq!(r.identity.sufficiency, Sufficiency::Sufficient);
}

#[test]
fn ec17_case_number_only_is_partial() {
    let r = parse("Cour constitutionnelle : R.const. 2245");
    assert_eq!(r.acts[0].references[0].kind, ReferenceKind::CaseNumber);
    assert_eq!(raws(&r, 0), vec!["R.const. 2245"]);
    assert_eq!(r.identity.sufficiency, Sufficiency::Partial);
}

#[test]
fn ec18_avenant_and_parent_contract() {
    let r = parse("Avenant n°1 au contrat de partage de production n°010/11");
    assert_eq!(r.acts[0].references[0].kind, ReferenceKind::SequenceNumber);
    assert_eq!(r.acts[1].document_type.reading.value, Some("contrat"));
    assert_eq!(raws(&r, 1), vec!["010/11"]);
    assert_eq!(r.acts[1].spec_relations(), vec!["amends"]);
    assert!(r.identity.basis.contains(&IdentityField::ParentContract));
    // The current fingerprint cannot encode the parent or the sequence number.
    assert_eq!(r.identity.sufficiency, Sufficiency::Insufficient);
    assert!(normalize(&r).key.is_none());
}

#[test]
fn ec19_protocol_parties() {
    let r = parse("Protocole d'accord entre la RDC et Jin Cheng Mining Limited");
    assert_eq!(
        r.acts[0].document_type.reading.value,
        Some("protocole_accord")
    );
    let names: Vec<_> = r.parties.iter().map(|p| p.m.raw.clone().unwrap()).collect();
    assert_eq!(names, vec!["la RDC", "Jin Cheng Mining Limited"]);
    assert!(r.subject_clause.is_none());
    assert!(r.has_flag(Flag::NoNumber) && r.has_flag(Flag::NoDate));
    assert_eq!(r.identity.sufficiency, Sufficiency::Partial);
}

#[test]
fn ec20_constitution() {
    let r = parse("Constitution du 18 février 2006");
    assert_eq!(r.family, IdentityFamily::Unnumbered);
    assert_eq!(iso(&r, 0).as_deref(), Some("2006-02-18"));
    assert!(r.has_flag(Flag::NoNumber));
    assert_eq!(r.identity.sufficiency, Sufficiency::Sufficient);
}

#[test]
fn agreement_fingerprints_require_reference_numbers_or_identifiable_parties() {
    for (title, expected) in [
        (
            "Convention relative aux droits des personnes handicapées",
            Sufficiency::Insufficient,
        ),
        ("Convention du 5 février 2024", Sufficiency::Insufficient),
        ("Convention n° 001/24", Sufficiency::Partial),
        (
            "Protocole d'accord entre le Ministère et la Société",
            Sufficiency::Partial,
        ),
        (
            "Protocole d'accord du 5 février 2024 entre le Ministère et la Société",
            Sufficiency::Sufficient,
        ),
    ] {
        let record = parse(title);
        assert_eq!(record.identity.sufficiency, expected, "{title}");
        assert_eq!(
            normalize(&record).key.is_some(),
            expected != Sufficiency::Insufficient,
            "{title}"
        );
    }
}

#[test]
fn g8_primary_subject_stops_before_operator() {
    let r = parse("Décret n° 24/13 du 14 octobre 2024 portant statut des mandataires publics et abrogeant le décret n° 13/056 du 21 octobre 2013");
    assert_eq!(
        subject(&r),
        ("statut des mandataires publics".into(), AppliesTo::Primary)
    );
    assert_eq!(r.acts[1].spec_relations(), vec!["repeals"]);
    assert_eq!(iso(&r, 1).as_deref(), Some("2013-10-21"));
}

#[test]
fn platform_rewritten_judicial_titles() {
    let opts = Options {
        jurisdiction: Some("Cour Commune de Justice et d'Arbitrage".into()),
        work_kind: Some("case-law".into()),
        ..Options::default()
    };
    let r = parse_title(
        "KINDO MOUMOUNI C/ Jean Claude MIANET -Arrêt N° 292/2020 du 1er octobre 2020",
        &opts,
    );
    assert_eq!(r.family, IdentityFamily::Judicial);
    assert_eq!(r.legal_order.value, Some("OHADA"));
    assert_eq!(r.jurisdiction.as_ref().unwrap().status, Status::Inferred);
    assert_eq!(raws(&r, 0), vec!["292/2020"]);
    assert_eq!(iso(&r, 0).as_deref(), Some("2020-10-01"));
    assert_eq!(r.parties.len(), 2);
    assert_eq!(r.identity.sufficiency, Sufficiency::Sufficient);

    let r = parse_title(
        "Arrêt Rôle Constitutionnel 1699 du 15 mars 2022 : demande en inconstitutionnalité",
        &Options {
            jurisdiction: Some("Cour constitutionnelle".into()),
            ..Options::default()
        },
    );
    assert_eq!(r.acts[0].references[0].kind, ReferenceKind::CaseNumber);
    assert_eq!(raws(&r, 0), vec!["Rôle Constitutionnel 1699"]);
    assert_eq!(iso(&r, 0).as_deref(), Some("2022-03-15"));
    assert_eq!(r.identity.sufficiency, Sufficiency::Partial);
}

#[test]
fn canonical_titles_rewrite_the_head_only() {
    let r = parse("ARRETE ministeriel n°  CAB-M/RHE/ASM/257/2026 du 16 Septembre 2026 portant cartographie des sites");
    assert_eq!(
        normalize(&r).canonical_title,
        "Arrêté ministériel n° CAB-M/RHE/ASM/257/2026 du 16 septembre 2026 portant cartographie des sites"
    );
}

#[test]
fn unparseable_titles_are_flagged_not_guessed() {
    let r = parse("Texte sans structure reconnue");
    assert!(r.has_flag(Flag::Unparseable) && r.has_flag(Flag::NeedsAdjudication));
    assert!(r.acts.is_empty());
}

#[test]
fn spans_always_reproduce_raw_text() {
    let titles = [
        "Arrêté interministériel n°007/CAB/MIN.AT/JLB/06/2026 et n°085/MIN.FIN/16/06/2026 du 16 juin 2026 portant mise en place « UGP » en sigle",
        "Loi n° 26/017 du 30 juin 2026 modifiant et complétant la loi n°17/001 du 08 février 2017 fixant les règles",
        "Protocole d'accord entre la RDC et Jin Cheng Mining Limited",
        "CCJA : Société X c/ Société Y, Arrêt n°046/2023 du 09 mars 2023",
    ];
    for title in titles {
        let r = parse(title);
        let chars: Vec<char> = title.chars().collect();
        let check = |span: Option<(usize, usize)>, raw: &Option<String>| {
            if let (Some((s, e)), Some(raw)) = (span, raw) {
                assert_eq!(&chars[s..e].iter().collect::<String>(), raw);
            }
        };
        for a in &r.acts {
            check(a.document_type.m.span, &a.document_type.m.raw);
            check(a.date.m.span, &a.date.m.raw);
            for x in &a.references {
                check(x.m.span, &x.m.raw);
            }
        }
        if let Some(s) = &r.subject_clause {
            check(s.m.span, &s.m.raw);
        }
        for p in &r.parties {
            check(p.m.span, &p.m.raw);
        }
    }
}

#[test]
fn citations_named_after_tel_que_describe_the_cited_act() {
    use lexcite::{scan, Statement};
    let c = scan(
        "Loi n° 18-006 du 27 juin 2018 modifiant et complétant la loi 06-006 du 9 mars 2006 portant organisation des élections, telle que modifiée et complétée par la loi 15-001 du 12 février 2015 et la loi 17-013 du 24 décembre 2017",
        Statement::Title,
    );
    assert_eq!(c.len(), 4);
    assert_eq!(c[1].relation.as_ref().unwrap().relation_type, "amends");
    assert!(c[2].relation.is_none() && c[3].relation.is_none());
}

#[test]
fn corpus_shapes_found_in_the_platform_works() {
    let r = parse("Arrêté interministériel n°012/CAB/MIN/PF/2022, n°200/CAB/MIN/AFF.FONC/2022,n°00058/CAB/MIN/TCD/2022 et n°145/CAB/MIN/FINANCES/2022 du 16 novembre 2022 portant x");
    assert_eq!(r.acts[0].references.len(), 4);
    assert_eq!(iso(&r, 0).as_deref(), Some("2022-11-16"));

    let r = parse("Arrêté interministériel n° CAB/MIN/PTNTIC/EON/JA/006/2018 et CAB/MIN/FINANCES/2018/015 du 15 février 2018 portant fixation des taux");
    assert_eq!(
        raws(&r, 0),
        vec![
            "CAB/MIN/PTNTIC/EON/JA/006/2018",
            "CAB/MIN/FINANCES/2018/015"
        ]
    );

    let r = parse("Décret n° 068/2003 3 avril 2003 portant statuts du cadastre minier");
    assert_eq!(iso(&r, 0).as_deref(), Some("2003-04-03"));

    let r =
        parse("Ordonnance d’organisation judiciaire n° 23/054 du 29 avril 2023 portant nomination");
    assert_eq!(raws(&r, 0), vec!["23/054"]);

    let r = parse("Edit n°007/AP/EQ/2022 du 28 novembre 2022 portant création d'un fonds");
    assert_eq!(normalize(&r).work_type, Some("edit"));

    let r = parse_title(
        "Antoine YALANZELE D’ANGOUALI C/ Union Gabonaise de Banque (UGB) Arrêt N° 332/2020 du 22 octobre 2020",
        &Options { jurisdiction: Some("Cour Commune de Justice et d'Arbitrage".into()), ..Options::default() },
    );
    assert_eq!(raws(&r, 0), vec!["332/2020"]);
    assert_eq!(r.parties.len(), 2);
}

#[test]
fn new_operators_name_a_relation_when_an_act_follows() {
    for (title, spec, platform) in [
        ("Arrêté ministériel n° 12/CAB/MIN/2024 du 3 mars 2024 portant suspension de l'Arrêté ministériel n° 015/CAB/MIN/2022 du 5 avril 2022", "suspends", "amends"),
        ("Décret n° 24/01 du 3 mars 2024 portant transposition de la Directive n° 02/2023 du 4 mai 2023", "transposes", "implements"),
        ("Arrêté ministériel n° 12/CAB/MIN/2024 du 3 mars 2024 portant annulation de l'Arrêté ministériel n° 015/CAB/MIN/2022 du 5 avril 2022", "withdraws", "repeals"),
        ("Décret n° 24/02 du 3 mars 2024 pris pour l'application de la Loi n° 18/001 du 9 mars 2018", "implements", "implements"),
        ("Loi n° 24/03 du 3 mars 2024 portant approbation de l'Accord du 2 février 2024", "other", "ratifies"),
        ("Loi n° 24/04 du 3 mars 2024 portant refonte de la Loi n° 06/006 du 9 mars 2006", "amends", "replaces"),
    ] {
        let r = parse(title);
        assert_eq!(r.acts.len(), 2, "{title}");
        assert_eq!(r.acts[1].spec_relations(), vec![spec], "{title}");
        assert_eq!(r.acts[1].relations[0].relation_type, platform, "{title}");
    }
}

#[test]
fn an_operator_with_no_act_after_it_opens_the_subject() {
    let r = parse("Décret n° 24/05 du 3 mars 2024 portant création, organisation et fonctionnement d'un établissement public");
    assert_eq!(r.acts.len(), 1);
    assert_eq!(
        subject(&r),
        (
            "création, organisation et fonctionnement d'un établissement public".into(),
            AppliesTo::Primary
        )
    );

    let r = parse("Décret n° 24/06 du 3 mars 2024 portant statut des agents et portant création du comité de suivi");
    assert_eq!(r.acts.len(), 1);
    assert_eq!(
        subject(&r).0,
        "statut des agents et portant création du comité de suivi"
    );
}

#[test]
fn the_longest_kind_phrase_wins() {
    for (title, spec, work_type, family) in [
        (
            "Loi de finances rectificative n° 24/001 du 3 mars 2024 pour l'exercice 2024",
            "loi_de_finances",
            "loi-de-finances-rectificative",
            IdentityFamily::Legislation,
        ),
        (
            "Loi de finances n° 23/055 du 27 décembre 2023 pour l'exercice 2024",
            "loi_de_finances",
            "loi-de-finances",
            IdentityFamily::Legislation,
        ),
        (
            "Loi constitutionnelle n° 11/002 du 20 janvier 2011 portant révision",
            "loi_constitutionnelle",
            "loi-constitutionnelle",
            IdentityFamily::Legislation,
        ),
        (
            "Édit provincial n° 001/2023 du 3 mars 2023 portant budget",
            "edit",
            "edit-provincial",
            IdentityFamily::Legislation,
        ),
        (
            "Arrêté municipal n° 12/2024 du 3 mars 2024 portant voirie",
            "arrete_municipal",
            "arrete-municipal",
            IdentityFamily::Administrative,
        ),
        (
            "Décret présidentiel n° 24/07 du 3 mars 2024 portant nomination",
            "decret_presidentiel",
            "decret-presidentiel",
            IdentityFamily::Administrative,
        ),
    ] {
        let r = parse(title);
        let n = normalize(&r);
        assert_eq!(r.acts[0].document_type.reading.value, Some(spec), "{title}");
        assert_eq!(n.work_type, Some(work_type), "{title}");
        assert_eq!(r.family, family, "{title}");
        assert!(
            n.canonical_title
                .starts_with(lexcite::lexicon::work_type_label(work_type).unwrap()),
            "{title}"
        );
    }
    let r = parse("Ordonnance de référé n° 12/2024 du 3 mars 2024");
    assert_eq!(r.family, IdentityFamily::Judicial);
    assert_eq!(normalize(&r).work_type, Some("ordonnance-de-refere"));
}

#[test]
fn a_finer_type_still_resolves_against_the_platform_type() {
    use lexcite::{scan, Statement, WorkIndex};
    let csv = "id,kind,type,title\n\
        w1,normative-act,law,Loi de finances n° 23/055 du 27 décembre 2023 pour l'exercice 2024\n\
        w2,normative-act,decree,Décret n° 23/055 du 27 décembre 2023 portant x\n";
    let idx = WorkIndex::from_csv(csv.as_bytes()).unwrap();
    let c = scan(
        "Vu la Loi de finances n° 23/055 du 27 décembre 2023",
        Statement::Text,
    );
    assert_eq!(idx.resolve(&c[0]).1.map(|w| w.id.as_str()), Some("w1"));
}

#[test]
fn joined_introducers_are_left_out_of_the_subject() {
    let r = parse("Loi n° 06-005 du 27 février 2006 modifiant et complétant certaines dispositions de la loi électorale");
    assert_eq!(r.acts.len(), 1);
    assert_eq!(
        subject(&r),
        (
            "certaines dispositions de la loi électorale".into(),
            AppliesTo::Primary
        )
    );

    let r = parse("Loi de finances n° 17-005 du 23 juin 2017 pour l’exercice 2017");
    assert_eq!(r.subject_clause.as_ref().unwrap().m.status, Status::Clear);
    assert_eq!(subject(&r).0, "l’exercice 2017");
}

#[test]
fn a_merging_act_replaces_the_acts_it_merges() {
    let r = parse("Arrêté interministériel n°001/CAB/MIN.REPA/GLM/HK/FBK/2026 et n°005/CAB/MIN-FP/MEL/ du 29 janvier 2026 modifiant, complétant et fusionnant l'Arrêté interministériel n°006/CAB/MIN.REPA/GLM/DC/HK-FBK-KEN/EN/2025 du 21 octobre 2025 portant création du comité");
    assert_eq!(r.acts.len(), 2);
    assert_eq!(
        raws(&r, 0),
        vec!["001/CAB/MIN.REPA/GLM/HK/FBK/2026", "005/CAB/MIN-FP/MEL/"]
    );
    assert_eq!(iso(&r, 0).as_deref(), Some("2026-01-29"));
    assert_eq!(
        r.acts[1].spec_relations(),
        vec!["amends", "completes", "other"]
    );
    assert_eq!(r.acts[1].relations[2].relation_type, "replaces");
    assert_eq!(
        raws(&r, 1),
        vec!["006/CAB/MIN.REPA/GLM/DC/HK-FBK-KEN/EN/2025"]
    );
    assert_eq!(
        subject(&r),
        ("création du comité".into(), AppliesTo::Related)
    );
}

mod citation_rules {
    use lexcite::{scan, Statement};

    fn rels(text: &str) -> Vec<(Vec<String>, Option<String>, Option<&'static str>)> {
        scan(text, Statement::Text)
            .into_iter()
            .map(|c| (c.numbers, c.date, c.relation.map(|r| r.relation_type)))
            .collect()
    }

    #[test]
    fn plural_kinds_name_one_joint_act() {
        let c = rels("Vu les Arretés Interministériels n° 005/CAB/MIN-ECONAT/2011, n°019/CAB/MINHYDRO/2011 et n°330/CAB/MIN/FINANCES/2011 du 31 décembre 2011 ;");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].0.len(), 3);
        assert_eq!(c[0].2, Some("based-on"));
    }

    #[test]
    fn a_date_after_the_name_of_the_act() {
        let c = rels("Vu la Convention du caissier de l’Etat du 20 janvier 2004, spécialement en ses articles 2 et 4;");
        assert_eq!(c[0].1.as_deref(), Some("2004-01-20"));
        // A comma ends the name: the date after it belongs to no act.
        let c = rels("Vu la Constitution, telle que révisée le 20 janvier 2011 ;");
        assert_eq!(c[0].1, None);
    }

    #[test]
    fn international_instruments_dated_after_a_comma_or_their_signature() {
        let c = rels("Vu la Convention sur les privilèges et immunités des Nations Unies, du 13 février 1946 ;");
        assert_eq!(
            (c[0].1.as_deref(), c[0].2),
            (Some("1946-02-13"), Some("based-on"))
        );
        let c = rels("Vu la Convention de Vienne sur les relations diplomatiques, adoptée du 18 avril 1961 ;");
        assert_eq!(c[0].1.as_deref(), Some("1961-04-18"));
        // Signed on one date and revised on another: the signature dates the treaty.
        let c = rels("Vu le Traité relatif à l'Organisation pour l'Harmonisation en Afrique du Droit des Affaires (OHADA) signé à Port-Louis le 17 octobre 1993, tel que révisé à Québec le 17 octobre 2008 ;");
        assert_eq!(c[0].1.as_deref(), Some("1993-10-17"));
        // The act a protocol is attached to is part of its name, and borrows no date.
        let c = scan("Vu le Protocole à la Charte africaine des droits de l’homme et des peuples relatif aux droits des femmes du 11 juillet 2003 ;", Statement::Text);
        assert_eq!(c.len(), 1);
        assert_eq!(
            (c[0].work_type, c[0].date.as_deref()),
            (Some("protocole"), Some("2003-07-11"))
        );
        // The attached act's own date is skipped when a later one dates the protocol.
        let c = scan("Vu le Protocole additionnel aux Conventions de Genève du 12 août 1949 relatif à la protection des victimes des conflits armés non internationaux du 8 juin 1977 ;", Statement::Text);
        assert_eq!(c[0].date.as_deref(), Some("1977-06-08"));
        // A comma before anything else still ends the name.
        let c =
            rels("Vu la Convention de Vienne, spécialement en son article 31, du 23 mai 1969 ;");
        assert_eq!(c.len(), 0);
    }

    #[test]
    fn names_run_through_describers_and_making_participles() {
        for (text, day) in [
            ("Vu l'Acte uniforme portant organisation des sûretés du 15 décembre 2010 ;", "2010-12-15"),
            ("Vu l’Ordonnance 07/2012/CCJA rendue le 18 avril 2012 par le Président de la Cour ;", "2012-04-18"),
            ("Par ordonnance prise en date du 07 mars 2023, la première présidente désigna le rapporteur", "2023-03-07"),
            // A word that recalls an act already named keeps its date.
            ("Vu la nécessité de mettre en application la loi précitée du 25 juin 2011;", "2011-06-25"),
        ] {
            assert_eq!(rels(text)[0].1.as_deref(), Some(day), "{text}");
        }
        // The date after « ratifiée » is the ratification's, not the convention's.
        assert!(rels("Vu la Convention relative aux droits des personnes handicapées, ratifiée par la République Démocratique du Congo en date du 14 septembre 2015 ;").is_empty());
    }

    #[test]
    fn passive_phrases_act_on_the_act_named_before_or_after() {
        assert_eq!(rels("L’Ordonnance n° 81-067 du 07 mai 1981 ainsi que toutes les dispositions antérieures contraires au présent Décret sont abrogées.")[0].2, Some("repeals"));
        assert_eq!(rels("Sont abrogées l’Ordonnance n° 14/010 du 14 mai 2014 ainsi que toutes les dispositions contraires.")[0].2, Some("repeals"));
        assert_eq!(rels("Les articles 11 et 190 de la Loi n° 22-069 du 27 décembre 2022 sont modifiés comme suit :")[0].2, Some("partially-amends"));
        assert_eq!(
            rels("Article 2 : Le Décret n° 051/2001 du 19 septembre 2001 est abrogé.")[0].2,
            Some("repeals")
        );
        // Followed by « par », the same words are incoming.
        let c = scan(
            "Le présent arrêté est abrogé par le Décret n° 13/015 du 29 mai 2013",
            Statement::Text,
        );
        let r = c[0].relation.as_ref().unwrap();
        assert_eq!(
            (r.relation_type, r.direction),
            ("repeals", lexcite::citation::Direction::Incoming)
        );
    }

    #[test]
    fn tel_que_before_any_act_does_not_speak_for_this_text() {
        let c = rels("Vu tel que modifié et complété à ce jour le décret 20/025 du 12 octobre 2020, le décret 18/018 du 24 mai 2018 portant création ;");
        assert_eq!(
            c.iter().map(|x| x.2).collect::<Vec<_>>(),
            vec![Some("based-on"), Some("based-on")]
        );
    }

    #[test]
    fn the_scope_word_list_names_parts_and_adverbs_only_restrict_the_phrase() {
        for text in [
            "abrogeant le chapitre II du Décret n° 13/015 du 29 mai 2013",
            "modifiant l'art. 3 de la Loi n° 11/002 du 20 janvier 2011",
            "modifiant la sous-section 2 du Décret n° 13/015 du 29 mai 2013",
            "modifiant l'intitulé de la Loi n° 11/002 du 20 janvier 2011",
        ] {
            assert!(
                rels(text)[0].2.is_some_and(|r| r.starts_with("partially-")),
                "{text}"
            );
        }
        assert_eq!(
            rels("Article 4 : abrogé partiellement par le Décret n° 13/015 du 29 mai 2013")[0].2,
            Some("partially-repeals")
        );
        assert_eq!(
            rels("abroge notamment le Décret n° 13/015 du 29 mai 2013")[0].2,
            Some("repeals")
        );
        assert_eq!(
            rels("abroge uniquement le Décret n° 13/015 du 29 mai 2013")[0].2,
            Some("repeals")
        );
    }

    #[test]
    fn a_scope_narrows_the_act_it_is_attached_to() {
        // The article of the cited law, not of this text: not partial.
        assert_eq!(
            rels("*Modifié par l’article 1er de la Loi n° 11-003 du 25 juin 2011.")[0].2,
            Some("amends")
        );
        // This text's article before the phrase: partial.
        assert_eq!(
            rels("Article 13. - Modifié par l’article 1er du Décret n° 011/43 du 22 novembre 2011")
                [0]
            .2,
            Some("partially-amends")
        );
        // A sentence stop ends this text's unit.
        assert_eq!(rels("dans les conditions fixées à l'article 12 de la présente ordonnance. ( - Modifié par l'Ordonnance n° 76-366 du 23 décembre 1976 )")[0].2, Some("amends"));
        // The scope is attached to the act, or to an annex of it.
        assert_eq!(rels("Sont abrogées toutes les dispositions contraires au présent Décret, notamment le Décret n° 10/22 du 02 juin 2010.")[0].2, Some("repeals"));
        assert_eq!(rels("modifiant et complétant l’annexe I à l’arrêté interministériel 001/CAB/MIN-ECONAT/2010 du 13 mai 2010")[0].2, Some("partially-amends"));
    }
}

#[test]
fn procedural_notices_and_rolls_followed_by_a_description() {
    let case_law = |title: &str| {
        parse_title(
            title,
            &Options {
                work_kind: Some("case-law".into()),
                ..Options::default()
            },
        )
    };
    let r = case_law("Requête abréviative de délai");
    assert_eq!(normalize(&r).work_type, Some("acte-de-procedure"));
    assert!(!r.has_flag(Flag::Unparseable));

    // « du » opens no date here: the roll stays the case number.
    for title in [
        "Rôle Constitutionnel 2165 - Requête du président du Bureau provisoire en appréciation de la conformité",
        "Rôle Civil 5053/I – Acte de signification du jugement",
    ] {
        let r = case_law(title);
        assert_eq!(r.acts[0].references[0].kind, ReferenceKind::CaseNumber, "{title}");
        assert_eq!(r.identity.sufficiency, Sufficiency::Partial, "{title}");
    }

    let r = case_law("Ordonnance de référé n° 12/2024 du 3 mars 2024");
    assert_eq!(normalize(&r).work_type, Some("ordonnance-de-refere"));
    assert_eq!(r.acts[0].document_type.reading.value, Some("other"));
}

#[test]
fn a_possessive_introduces_a_second_cited_act() {
    let r = parse("Loi n° 24/022 du 30 décembre 2024 autorisant la ratification de l’accord de coopération et de son avenant portant sur l’exploitation des hydrocarbures");
    let kinds: Vec<_> = r.acts[1..]
        .iter()
        .map(|a| a.document_type.reading.value)
        .collect();
    assert_eq!(kinds, vec![Some("accord"), Some("avenant")]);
}

#[test]
fn courts_resolve_to_the_platform_jurisdiction_however_they_are_written() {
    let prefixed = parse("CCJA : Société X c/ Société Y, Arrêt n°046/2023 du 09 mars 2023");
    let hinted = parse_title(
        "Société X c/ Société Y, Arrêt n°046/2023 du 09 mars 2023",
        &Options {
            jurisdiction: Some("Cour Commune de Justice et d'Arbitrage".into()),
            ..Options::default()
        },
    );
    let (a, b) = (normalize(&prefixed), normalize(&hinted));
    assert_eq!(
        a.jurisdiction,
        Some("cour-commune-de-justice-et-d-arbitrage")
    );
    assert_eq!(a.key, b.key);

    let csj = normalize(&parse(
        "CSJ : X C/ MINISTERE PUBLIC -Arrêt RP.1695 du 27 février 1996",
    ));
    assert_eq!(csj.jurisdiction, Some("cour-supreme-de-justice"));

    // The court mention ends with the jurisdiction's name, not the registry words after it.
    let r = parse("TRIBUNAL DE GRANDE INSTANCE DE KANANGA GREFFE CIVIL Ville de Kananga R.C. 2550 – Avenir simple");
    assert_eq!(
        r.jurisdiction.unwrap().raw.as_deref(),
        Some("TRIBUNAL DE GRANDE INSTANCE DE KANANGA")
    );

    // A court the table does not name keeps its name and no key.
    let n = normalize(&parse(
        "Cour d'appel : Arrêt RA 244/CA/KOR du 30 novembre 2022 - Annulation",
    ));
    assert_eq!(n.jurisdiction, None);
}

/// The Work Type `normalize` gives, for a judicial title (`case-law`) or not.
fn filed(title: &str, case_law: bool) -> Option<&'static str> {
    let opts = Options {
        work_kind: case_law.then(|| "case-law".to_string()),
        ..Options::default()
    };
    normalize(&parse_title(title, &opts)).work_type
}

#[test]
fn a_decision_that_opens_with_a_roll_is_filed_on_that_roll() {
    assert_eq!(
        filed("Arrêt R.Const. 1563 du 12 mars 2021 - X", true),
        Some("role-constitutionnel")
    );
    assert_eq!(
        filed(
            "Rôle Pénal 2695- M. B C/ M.P & Mme A. HA -ARRET du 13 septembre 2017",
            true
        ),
        Some("role-penal")
    );
    assert_eq!(
        filed(
            "Ordonnance en référé suspension Rôle des Ordonnances en Référé 376 du 11 février 2022 – M",
            true
        ),
        Some("role-des-ordonnances-en-refere")
    );
    assert_eq!(
        filed(
            "Rôle Constitutionnel 878 - Requête en appréciation de la conformité à la Constitution",
            true
        ),
        Some("role-constitutionnel")
    );
}

#[test]
fn a_roll_further_on_or_a_notice_on_a_roll_is_not_filed_on_it() {
    // A roll after the parties leaves the decision an arrêt, as on the platform.
    assert_eq!(
        filed(
            "CSJ : X C/ MINISTERE PUBLIC -Arrêt RP.1695 du 27 février 1996",
            true
        ),
        Some("arret")
    );
    assert_eq!(
        filed("Rôle Administratif 319/95 – Acte de Notification", true),
        Some("acte-de-procedure")
    );
    assert_eq!(
        filed(
            "Rôle Civil 2770 – Signification de requête de pourvoi en cassation",
            true
        ),
        Some("acte-de-procedure")
    );
}

#[test]
fn platform_work_types_lexcite_did_not_read_before() {
    assert_eq!(
        filed(
            "Ordre de service n° DG/007/2012 du 27 avril 2012 - Réduction",
            false
        ),
        Some("ordre-de-service")
    );
    assert_eq!(
        filed(
            "Pacte international relatif aux droits civils et politiques du 16 décembre 1966",
            false
        ),
        Some("pacte")
    );
    assert_eq!(
        filed(
            "Code de bonne conduite des partis politiques du 2 août 2011",
            false
        ),
        Some("code-de-conduite")
    );
    assert_eq!(
        filed(
            "Formulaire - Déclaration de mouvement du travailleur",
            false
        ),
        Some("formulaire")
    );
}

#[test]
fn a_common_noun_type_after_an_operator_is_no_act() {
    let r = parse("Arrêté ministériel n° 212/CAB/MIN/J&DH/2014 du 2 décembre 2014 portant approbation du formulaire unique de demande");
    assert_eq!(r.acts.len(), 1);
}

fn canonical(title: &str) -> String {
    normalize(&parse(title)).canonical_title
}

#[test]
fn a_canonical_title_keeps_every_word_of_the_title() {
    assert_eq!(
        canonical("Avenant n°009/2024 au contrat n°003/MIN-ERH/CGPMP/GCK/A01/MT/2018 du 11 août 2018 relatif à : l'approvisionnement"),
        "Avenant n° 009/2024 au contrat n°003/MIN-ERH/CGPMP/GCK/A01/MT/2018 du 11 août 2018 relatif à : l'approvisionnement"
    );
    assert_eq!(
        canonical("Décret d’organisation judiciaire n° 072/2003 du 03 avril 2003 portant nomination des magistrats"),
        "Décret d'organisation judiciaire n° 072/2003 du 3 avril 2003 portant nomination des magistrats"
    );
    assert_eq!(
        canonical("Arrêt Rôle Constitutionnel 1606 du 01 mars 2022 : Requête de Monsieur X en interprétation"),
        "Arrêt RCONST 1606 du 1er mars 2022 : Requête de Monsieur X en interprétation"
    );
}

#[test]
fn a_canonical_title_writes_the_type_as_the_title_does() {
    assert_eq!(
        canonical(
            "Note de service N° 01/137/DGI/2013 du 2 juillet 2013 - Institution d'une annexe"
        ),
        "Note de service n° 01/137/DGI/2013 du 2 juillet 2013 - Institution d'une annexe"
    );
    assert_eq!(
        canonical("CODE DE BONNE CONDUITE des partis politiques du 2 août 2011"),
        "Code de bonne conduite des partis politiques du 2 août 2011"
    );
}

#[test]
fn a_decision_named_after_its_parties_puts_its_identification_first() {
    assert_eq!(
        canonical("La Société X C/ la Société Y -Arrêt n°020/2011 du 06 décembre 2011"),
        "Arrêt n° 020/2011 du 6 décembre 2011 - La Société X c/ la Société Y"
    );
    assert_eq!(
        canonical("Madame A C/ la Société B – ORDONNANCE N°0168/PMK/ DU 04 JUIN 2014"),
        "Ordonnance n° 0168/PMK/ du 4 juin 2014 - Madame A c/ la Société B"
    );
}

#[test]
fn a_bare_day_after_the_type_is_the_date() {
    let n = normalize(&parse(
        "Arrêté ministériel 1er juin 1960 — Succession des Belges",
    ));
    assert!(n.numbers.is_empty());
    assert_eq!(n.date.as_deref(), Some("1960-06-01"));
}

#[test]
fn a_roll_after_the_number_prefix_belongs_to_the_number() {
    let n = normalize(&parse("CSJ : X contre Y - Arrêt N° RC 1565 du 30 mai 1990"));
    assert_eq!(n.numbers, vec!["RC1565"]);
    assert_eq!(n.date.as_deref(), Some("1990-05-30"));
}

#[test]
fn a_roll_is_one_short_code_however_the_title_writes_it() {
    for title in [
        "Arrêt RCONST 1563 du 29 juillet 2021",
        "Arrêt R const 1563 du 29 juillet 2021",
        "Arrêt Rôle Constitutionnel 1563 du 29 juillet 2021",
    ] {
        let n = normalize(&parse(title));
        assert_eq!(n.case_numbers, vec!["RCONST1563"], "{title}");
        assert_eq!(
            n.canonical_title, "Arrêt RCONST 1563 du 29 juillet 2021",
            "{title}"
        );
    }
    let spelled = normalize(&parse("Rôle Civil 1606 - X C/ Y -Arrêt du 3 mars 2021"));
    let short = normalize(&parse("RC 1606 - X C/ Y -Arrêt du 3 mars 2021"));
    assert_eq!(spelled.case_numbers, vec!["RC1606"]);
    assert_eq!(spelled.key, short.key);
}

#[test]
fn a_roll_that_opens_the_title_before_its_parties_is_the_case_number() {
    let n = normalize(&parse(
        "Rôle Pénal 292 - UN. BUN. C/ M.P. & M. CAR. D –ARRET du 25/11/2019",
    ));
    assert_eq!(n.case_numbers, vec!["RP292"]);
    assert_eq!(n.date.as_deref(), Some("2019-11-25"));
    assert_eq!(
        n.canonical_title,
        "Arrêt RP 292 du 25 novembre 2019 - UN. BUN. c/ M.P. & M. CAR. D"
    );
}

#[test]
fn rolls_chained_after_a_slash_are_one_case_number_in_any_spelling() {
    let spelled = normalize(&parse(
        "Rôle Pénal 839 / Rôle Pénal 4719 -M. A C/ M.P -ARRET du 22/01/2020",
    ));
    let short = normalize(&parse("RP 839/RP 4719 -M. A C/ M.P -ARRET du 22/01/2020"));
    let spaced = normalize(&parse("RP 839 / RP 4719 -M. A C/ M.P -ARRET du 22/01/2020"));
    assert_eq!(spaced.case_numbers, vec!["RP839/RP4719"]);
    assert_eq!(spaced.key, short.key);
    assert_eq!(spelled.case_numbers, vec!["RP839/RP4719"]);
    assert_eq!(spelled.key, short.key);
    assert_eq!(
        spelled.canonical_title,
        "Arrêt RP 839 / RP 4719 du 22 janvier 2020 - M. A c/ M.P"
    );
}

/// A title read as a decision of a court, as the corpus does with `kind`.
fn case_law(title: &str) -> lexcite::Normalized {
    let opts = Options {
        work_kind: Some("case-law".to_string()),
        ..Options::default()
    };
    normalize(&parse_title(title, &opts))
}

#[test]
fn a_constitutional_roll_written_cont_or_const_is_rconst() {
    for title in [
        "R. cont. 2320 - Exception d'inconstitutionnalité",
        "R.Const. 2320 - Exception d'inconstitutionnalité",
        "Rôle Constitutionnel 2320 - Exception d'inconstitutionnalité",
    ] {
        let n = case_law(title);
        assert_eq!(n.case_numbers, vec!["RCONST2320"], "{title}");
        assert_eq!(
            n.canonical_title, "RCONST 2320 - Exception d'inconstitutionnalité",
            "{title}"
        );
        assert_eq!(n.work_type, Some("role-constitutionnel"), "{title}");
    }
}

#[test]
fn a_revision_roll_is_rrev_with_a_space() {
    let n = case_law("R.Rév/021 - Monsieur RAHIM DHROLIA, contre : Madame X");
    assert_eq!(n.case_numbers, vec!["RREV021"]);
    assert_eq!(
        n.canonical_title,
        "RREV 021 - Monsieur RAHIM DHROLIA, contre : Madame X"
    );
}

#[test]
fn an_order_with_qualifiers_before_its_roll_has_that_case_number() {
    for (title, code, work_type) in [
        (
            "Ordonnance en référé-liberté Rôle des Ordonnances en Référé 018 du 19 mai 2022 : X",
            "ROR018",
            "role-des-ordonnances-en-refere",
        ),
        (
            "Ordonnance en référé-liberté en appel RORA 037 du 7 juin 2022 : X",
            "RORA037",
            "role-des-ordonnances-en-refere-en-appel",
        ),
        (
            "Ordonnance en référé suspension : ROR 407/422 du 2 juin 2022 : X",
            "ROR407/422",
            "role-des-ordonnances-en-refere",
        ),
    ] {
        let n = case_law(title);
        assert_eq!(n.case_numbers, vec![code], "{title}");
        assert_eq!(n.work_type, Some(work_type), "{title}");
    }
}

#[test]
fn a_roll_after_n_is_written_as_a_roll() {
    let n = case_law("CSJ : X contre Y - Arrêt N°R.P 1083 du 26 juin 1990");
    assert_eq!(n.numbers, vec!["RP1083"]);
    assert_eq!(
        n.canonical_title,
        "Arrêt n° RP 1083 du 26 juin 1990 - X contre Y"
    );
}

#[test]
fn the_subject_keeps_its_introducer_and_belongs_to_the_primary_act_only() {
    let subject = |title: &str| normalize(&parse(title)).subject;

    assert_eq!(
        subject("Loi n° 16-009 du 15 juillet 2016 portant sur l'énergie").as_deref(),
        Some("portant sur l'énergie")
    );
    assert_eq!(
        subject("Décret n° 18/027 du 14 juillet 2018 fixant l'organisation des services publics")
            .as_deref(),
        Some("fixant l'organisation des services publics")
    );
    assert_eq!(subject("Loi n° 16-009 du 15 juillet 2016"), None);
    assert_eq!(
        subject(
            "Loi modifiant la loi n° 11/002 du 20 janvier 2011 portant revision de la constitution"
        ),
        None
    );
}

#[test]
fn a_title_says_which_fields_it_lacks_to_be_sufficient() {
    let missing = |title: &str| normalize(&parse(title)).missing;

    assert!(missing("Loi n° 16-009 du 15 juillet 2016").is_empty());
    assert_eq!(missing("Loi n° 16-009"), vec!["date"]);
    assert_eq!(missing("Loi du 15 juillet 2016"), vec!["number"]);
    assert_eq!(missing("n° 16-009 du 15 juillet 2016"), vec!["type"]);
    assert_eq!(missing("Loi"), vec!["number", "date"]);
}
