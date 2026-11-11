//! Closed word lists: document kinds, relation operators, subject introducers,
//! courts and months.
//!
//! All entries are folded (lower-case, no accents). Within a list, a longer
//! phrase comes before its prefix, because the first match wins. Each entry
//! names both vocabularies it belongs to: the closed `document_type` value of
//! the annotation specification, and the Work Type key of the Leganews
//! platform (`WorkTypeCatalogue`), which is finer (an `arrêté départemental`
//! is `other` for the specification and `departmental-order` for the platform).

/// The coarse family of an act (specification, section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    Legislation,
    Administrative,
    Judicial,
    Agreement,
    Unnumbered,
    Other,
    Unknown,
}

/// One way of naming a kind of act.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentKind {
    pub words: &'static [&'static str],
    /// Value of the specification's closed `document_type` list.
    pub spec: &'static str,
    /// Work Type key of the platform (`taxonomy` of `work_types`).
    pub work_type: &'static str,
    pub family: Family,
}

const fn kind(
    words: &'static [&'static str],
    spec: &'static str,
    work_type: &'static str,
    family: Family,
) -> DocumentKind {
    DocumentKind {
        words,
        spec,
        work_type,
        family,
    }
}

use Family::*;

/// Kinds of normative acts and agreements, read anywhere a title or a citation names an act.
pub const NORMATIVE_KINDS: &[DocumentKind] = &[
    kind(
        &["arrete", "interministeriel"],
        "arrete_interministeriel",
        "interministerial-order",
        Administrative,
    ),
    kind(
        &["arrete", "interministerielle"],
        "arrete_interministeriel",
        "interministerial-order",
        Administrative,
    ),
    kind(
        &["arrete", "inter-ministeriel"],
        "arrete_interministeriel",
        "interministerial-order",
        Administrative,
    ),
    kind(
        &["arrete", "conjoint"],
        "arrete_interministeriel",
        "interministerial-order",
        Administrative,
    ),
    kind(
        &["arrete", "ministeriel"],
        "arrete_ministeriel",
        "ministerial-order",
        Administrative,
    ),
    kind(
        &["arrete", "ministerielle"],
        "arrete_ministeriel",
        "ministerial-order",
        Administrative,
    ),
    kind(
        &["arrete", "provincial"],
        "arrete_provincial",
        "provincial-order",
        Administrative,
    ),
    kind(
        &["arrete", "provinciale"],
        "arrete_provincial",
        "provincial-order",
        Administrative,
    ),
    kind(
        &["arrete", "du", "gouverneur"],
        "arrete_provincial",
        "provincial-order",
        Administrative,
    ),
    kind(
        &["arrete", "departemental"],
        "other",
        "departmental-order",
        Administrative,
    ),
    kind(
        &["arrete", "interdepartemental"],
        "other",
        "departmental-order",
        Administrative,
    ),
    kind(
        &["arrete", "du", "vice-premier", "ministre"],
        "arrete_ministeriel",
        "ministerial-order",
        Administrative,
    ),
    kind(
        &["arrete", "du", "premier", "ministre"],
        "arrete_ministeriel",
        "ministerial-order",
        Administrative,
    ),
    kind(
        &["arrete", "du", "ministre"],
        "arrete_ministeriel",
        "ministerial-order",
        Administrative,
    ),
    kind(
        &["loi", "organique"],
        "loi_organique",
        "organic-law",
        Legislation,
    ),
    kind(&["loi-cadre"], "loi", "framework-law", Legislation),
    kind(&["loi", "cadre"], "loi", "framework-law", Legislation),
    kind(
        &["ordonnance-loi"],
        "ordonnance_loi",
        "ordinance-law",
        Legislation,
    ),
    kind(
        &["ordonnance", "loi"],
        "ordonnance_loi",
        "ordinance-law",
        Legislation,
    ),
    kind(&["decret-loi"], "decret_loi", "decree-law", Legislation),
    kind(&["decret", "loi"], "decret_loi", "decree-law", Legislation),
    kind(
        &["protocole", "d", "accord"],
        "protocole_accord",
        "agreement",
        Agreement,
    ),
    kind(
        &["note", "circulaire"],
        "circulaire",
        "circular-note",
        Administrative,
    ),
    kind(
        &["instruction", "administrative"],
        "instruction",
        "instruction",
        Administrative,
    ),
    kind(
        &["reglement", "interieur"],
        "other",
        "internal-regulation",
        Administrative,
    ),
    kind(
        &["reglement", "communautaire"],
        "other",
        "community-regulation",
        Administrative,
    ),
    kind(
        &["decision", "communautaire"],
        "other",
        "community-decision",
        Administrative,
    ),
    kind(&["acte", "uniforme"], "other", "uniform-act", Legislation),
    kind(&["note", "de", "service"], "other", "note", Administrative),
    kind(
        &["ordonnance", "d", "organisation", "judiciaire"],
        "ordonnance",
        "ordinance",
        Legislation,
    ),
    kind(
        &["decret", "d", "organisation", "judiciaire"],
        "decret",
        "decree",
        Legislation,
    ),
    kind(
        &["note", "d", "orientation"],
        "other",
        "note",
        Administrative,
    ),
    kind(
        &["note", "d", "information"],
        "other",
        "note",
        Administrative,
    ),
    kind(
        &["communique", "officiel"],
        "other",
        "communique",
        Administrative,
    ),
    kind(&["loi"], "loi", "law", Legislation),
    kind(&["ordonnance"], "ordonnance", "ordinance", Legislation),
    kind(&["decret"], "decret", "decree", Legislation),
    kind(
        &["instruction"],
        "instruction",
        "instruction",
        Administrative,
    ),
    kind(&["circulaire"], "circulaire", "circular", Administrative),
    kind(
        &["decision"],
        "decision",
        "administrative-decision",
        Administrative,
    ),
    kind(
        &["constitution"],
        "constitution",
        "constitution",
        Unnumbered,
    ),
    kind(&["accord"], "accord", "international-agreement", Agreement),
    kind(&["convention"], "convention", "convention", Agreement),
    kind(&["contrat"], "contrat", "contract", Agreement),
    kind(&["avenant"], "avenant", "amendment-agreement", Agreement),
    kind(&["protocole"], "other", "protocol", Agreement),
    kind(&["traite"], "other", "treaty", Agreement),
    kind(&["charte"], "other", "charter", Other),
    kind(&["reglement"], "other", "regulation", Administrative),
    kind(&["directive"], "other", "directive", Administrative),
    kind(&["code"], "other", "code", Legislation),
    kind(&["edit"], "other", "edict", Legislation),
    kind(&["lettre"], "other", "letter", Administrative),
    kind(&["arrangement"], "other", "arrangement", Agreement),
    kind(&["avis", "au", "public"], "other", "notice", Administrative),
    kind(
        &["conseil", "des", "ministres"],
        "other",
        "council-of-ministers-report",
        Other,
    ),
    kind(&["communique"], "other", "communique", Administrative),
    kind(&["statuts"], "other", "statutes", Other),
    kind(&["note"], "other", "note", Administrative),
    kind(&["arret"], "arret", "court-ruling", Judicial),
    kind(&["jugement"], "jugement", "judgment", Judicial),
];

/// `Arrêté` with no qualifier: an order of unknown rank.
pub const BARE_ORDER: DocumentKind = kind(&["arrete"], "other", "order", Administrative);

/// Dotted abbreviations (`A.M.`, `A.I.M.`), matched on the folded characters.
pub const ABBREVIATED_KINDS: &[(&str, DocumentKind)] = &[
    (
        "a.i.m.",
        kind(
            &[],
            "arrete_interministeriel",
            "interministerial-order",
            Administrative,
        ),
    ),
    (
        "a.i.m",
        kind(
            &[],
            "arrete_interministeriel",
            "interministerial-order",
            Administrative,
        ),
    ),
    (
        "a.m.",
        kind(
            &[],
            "arrete_ministeriel",
            "ministerial-order",
            Administrative,
        ),
    ),
];

/// Kinds of decisions, read only in a judicial title, where `Ordonnance`
/// is an order of a court and `Avis` an advisory opinion.
pub const JUDICIAL_KINDS: &[DocumentKind] = &[
    kind(
        &["decision", "constitutionnelle"],
        "decision",
        "constitutional-decision",
        Judicial,
    ),
    kind(
        &["sentence", "arbitrale"],
        "other",
        "arbitration-award",
        Judicial,
    ),
    kind(
        &["demande", "d", "avis"],
        "avis",
        "advisory-opinion",
        Judicial,
    ),
    kind(&["arret"], "arret", "court-ruling", Judicial),
    kind(&["jugement"], "jugement", "judgment", Judicial),
    kind(&["avis"], "avis", "advisory-opinion", Judicial),
    kind(&["ordonnance"], "other", "court-order", Judicial),
    kind(&["decision"], "decision", "judicial-decision", Judicial),
    kind(&["sentence"], "other", "arbitration-award", Judicial),
    // Notices of procedure: numbered by roll, rendered by no court.
    kind(
        &["acte", "de", "signification"],
        "other",
        "procedural-act",
        Judicial,
    ),
    kind(&["exploit"], "other", "procedural-act", Judicial),
    kind(&["extrait"], "other", "procedural-act", Judicial),
    kind(&["assignation"], "other", "procedural-act", Judicial),
];

/// What an act does to the act it cites. Each operator names the relation
/// in the specification's list and the platform's Relation Type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operator {
    pub words: &'static [&'static str],
    pub spec: &'static str,
    pub relation_type: &'static str,
}

const fn op(
    words: &'static [&'static str],
    spec: &'static str,
    relation_type: &'static str,
) -> Operator {
    Operator {
        words,
        spec,
        relation_type,
    }
}

/// Operators linking the primary act to a related act (rule G1, section 4).
///
/// An operator only names a relation when an act follows it. Many open a
/// subject as well (« portant création de la commission… »); the parser then
/// reads them as the subject's introducer. `modifiant et complétant` is not
/// listed: the parser joins `modifiant` and `complétant` and keeps both
/// relations, as EC06 requires.
pub const OPERATORS: &[Operator] = &[
    // Application and execution.
    op(
        &["portant", "mesures", "d", "application"],
        "implements",
        "implements",
    ),
    op(
        &["portant", "mesures", "d", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["portant", "mesure", "d", "application"],
        "implements",
        "implements",
    ),
    op(
        &["portant", "mesure", "d", "execution"],
        "implements",
        "implements",
    ),
    op(&["portant", "application"], "implements", "implements"),
    op(&["portant", "execution"], "implements", "implements"),
    op(
        &["fixant", "les", "modalites", "d", "application"],
        "implements",
        "implements",
    ),
    op(
        &["fixant", "les", "modalites", "d", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["fixant", "la", "modalite", "d", "application"],
        "implements",
        "implements",
    ),
    op(
        &["fixant", "la", "modalite", "d", "execution"],
        "implements",
        "implements",
    ),
    op(&["pris", "en", "application"], "implements", "implements"),
    op(&["prise", "en", "application"], "implements", "implements"),
    op(&["prises", "en", "application"], "implements", "implements"),
    op(&["pris", "en", "execution"], "implements", "implements"),
    op(&["prise", "en", "execution"], "implements", "implements"),
    op(&["prises", "en", "execution"], "implements", "implements"),
    op(
        &["pris", "pour", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["prise", "pour", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["prises", "pour", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["pris", "pour", "l", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["prise", "pour", "l", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["prises", "pour", "l", "execution"],
        "implements",
        "implements",
    ),
    op(
        &["relatif", "a", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["relative", "a", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["relatifs", "a", "l", "application"],
        "implements",
        "implements",
    ),
    op(
        &["relatives", "a", "l", "application"],
        "implements",
        "implements",
    ),
    // Transposition of directives and supranational law.
    op(&["portant", "transposition"], "transposes", "implements"),
    op(
        &["portant", "mesures", "de", "transposition"],
        "transposes",
        "implements",
    ),
    op(&["transposant"], "transposes", "implements"),
    // Modification, revision, recasting and rectification.
    op(&["portant", "modification"], "amends", "amends"),
    op(&["portant", "revision"], "amends", "amends"),
    op(&["portant", "rectification"], "amends", "amends"),
    op(&["portant", "refonte"], "amends", "replaces"),
    op(&["portant", "reformation"], "amends", "amends"),
    op(&["modifiant"], "amends", "amends"),
    op(&["rectifiant"], "amends", "amends"),
    op(&["revisant"], "amends", "amends"),
    op(&["reformant"], "amends", "amends"),
    // Completion.
    op(&["portant", "complement"], "completes", "amends"),
    op(&["completant"], "completes", "amends"),
    // Repeal, suppression and lapse.
    op(&["portant", "abrogation"], "repeals", "repeals"),
    op(&["abrogeant"], "repeals", "repeals"),
    op(&["supprimant"], "repeals", "repeals"),
    op(&["portant", "caducite"], "repeals", "repeals"),
    op(&["constatant", "la", "caducite"], "repeals", "repeals"),
    // Withdrawal and annulment.
    op(&["portant", "retrait"], "withdraws", "repeals"),
    op(&["rapportant"], "withdraws", "repeals"),
    op(&["portant", "annulation"], "withdraws", "repeals"),
    op(&["annulant"], "withdraws", "repeals"),
    // Prorogation, renewal and extension.
    op(&["portant", "prorogation"], "extends", "amends"),
    op(&["prorogeant"], "extends", "amends"),
    op(&["portant", "reconduction"], "extends", "amends"),
    op(&["reconduisant"], "extends", "amends"),
    op(&["portant", "renouvellement"], "extends", "amends"),
    op(&["renouvelant"], "extends", "amends"),
    op(&["portant", "extension"], "extends", "amends"),
    op(&["etendant"], "extends", "amends"),
    // Replacement and substitution.
    op(&["portant", "remplacement"], "other", "replaces"),
    op(&["remplacant"], "other", "replaces"),
    op(&["portant", "substitution"], "other", "replaces"),
    op(&["substituant"], "other", "replaces"),
    // Ratification, accession, approval and signature.
    op(&["portant", "ratification"], "other", "ratifies"),
    op(&["autorisant", "la", "ratification"], "other", "ratifies"),
    op(&["ratifiant"], "other", "ratifies"),
    op(&["portant", "adhesion"], "other", "ratifies"),
    op(&["autorisant", "l", "adhesion"], "other", "ratifies"),
    op(&["portant", "approbation"], "other", "ratifies"),
    op(&["autorisant", "l", "approbation"], "other", "ratifies"),
    op(&["approuvant"], "other", "ratifies"),
    op(&["autorisant", "la", "signature"], "other", "ratifies"),
    // Interpretation.
    op(&["interpretant"], "other", "interprets"),
    op(&["portant", "interpretation"], "other", "interprets"),
    // Creation, institution and organisation. `creates` is not a platform
    // Relation Type; it stays inside the crate.
    op(&["portant", "creation"], "creates", "creates"),
    op(&["creant"], "creates", "creates"),
    op(&["portant", "institution"], "creates", "creates"),
    op(&["instituant"], "creates", "creates"),
    op(&["portant", "organisation"], "other", "implements"),
    op(&["organisant"], "other", "implements"),
    op(&["portant", "reorganisation"], "amends", "implements"),
    op(&["reorganisant"], "amends", "implements"),
    // Derogation and suspension.
    op(&["portant", "suspension"], "suspends", "amends"),
    op(&["suspendant"], "suspends", "amends"),
    op(&["portant", "derogation"], "other", "amends"),
    op(&["derogeant"], "other", "amends"),
];

/// Words that open a subject clause. The introducer is excluded from the span.
pub const INTRODUCERS: &[&str] = &[
    "portant",
    "fixant",
    "relatif",
    "relative",
    "relatifs",
    "relatives",
    "concernant",
    "determinant",
    "instituant",
    "creant",
    "organisant",
    "reglementant",
    "approuvant",
    "autorisant",
    "accordant",
    "nommant",
    "conferant",
    "definissant",
    "etablissant",
    "instaurant",
    "designant",
    "agreant",
    "octroyant",
    "attribuant",
    "habilitant",
    "interdisant",
    "suspendant",
    "declarant",
    "prescrivant",
    "precisant",
    "ordonnant",
    "mettant",
    "reconnaissant",
    "sur",
];

/// Articles that may precede a cited act after an operator.
pub const DETERMINERS: &[&str] = &["le", "la", "les", "l", "au", "aux", "de", "du", "des", "d"];

/// A court recognised at the start of a judicial title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Court {
    /// Folded prefix of its name.
    pub name: &'static str,
    /// Jurisdiction code of the specification (rule G10).
    pub jurisdiction: &'static str,
}

/// Courts. A court name opens the title and is followed by `:` or a dash.
pub const COURTS: &[Court] = &[
    Court {
        name: "cour commune de justice et d'arbitrage",
        jurisdiction: "OHADA",
    },
    Court {
        name: "ccja",
        jurisdiction: "OHADA",
    },
    Court {
        name: "lccja",
        jurisdiction: "OHADA",
    },
    Court {
        name: "cour constitutionnelle",
        jurisdiction: "CD",
    },
    Court {
        name: "cour de cassation",
        jurisdiction: "CD",
    },
    Court {
        name: "conseil d'etat",
        jurisdiction: "CD",
    },
    Court {
        name: "conseil d' etat",
        jurisdiction: "CD",
    },
    Court {
        name: "cour supreme de justice",
        jurisdiction: "CD",
    },
    Court {
        name: "la cour supreme",
        jurisdiction: "CD",
    },
    Court {
        name: "csj",
        jurisdiction: "CD",
    },
    Court {
        name: "haute cour militaire",
        jurisdiction: "CD",
    },
    Court {
        name: "cour militaire",
        jurisdiction: "CD",
    },
    Court {
        name: "cour d'appel",
        jurisdiction: "CD",
    },
    Court {
        name: "cour des comptes",
        jurisdiction: "CD",
    },
    Court {
        name: "le tribunal",
        jurisdiction: "CD",
    },
    Court {
        name: "tribunal",
        jurisdiction: "CD",
    },
];

/// Full month names and the abbreviations the corpus uses, with their number.
pub const MONTHS: &[(&str, u32)] = &[
    ("janvier", 1),
    ("janv", 1),
    ("fevrier", 2),
    ("fevr", 2),
    ("fev", 2),
    ("mars", 3),
    ("avril", 4),
    ("avr", 4),
    ("mai", 5),
    ("juin", 6),
    ("juillet", 7),
    ("juil", 7),
    ("aout", 8),
    ("septembre", 9),
    ("sept", 9),
    ("octobre", 10),
    ("oct", 10),
    ("novembre", 11),
    ("nov", 11),
    ("decembre", 12),
    ("dec", 12),
];

/// French month names, for writing a canonical date.
pub const MONTH_NAMES: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// The French name of a platform Work Type key, as `WorkTypeCatalogue::LABELS` writes it.
pub fn work_type_label(key: &str) -> Option<&'static str> {
    Some(match key {
        "organic-law" => "Loi organique",
        "framework-law" => "Loi-cadre",
        "law" => "Loi",
        "ordinance-law" => "Ordonnance-loi",
        "decree-law" => "Décret-loi",
        "ordinance" => "Ordonnance",
        "decree" => "Décret",
        "interministerial-order" => "Arrêté interministériel",
        "departmental-order" => "Arrêté départemental",
        "provincial-order" => "Arrêté provincial",
        "ministerial-order" => "Arrêté ministériel",
        "order" => "Arrêté",
        "community-decision" => "Décision communautaire",
        "administrative-decision" => "Décision",
        "instruction" => "Instruction",
        "circular-note" => "Note circulaire",
        "circular" => "Circulaire",
        "note" => "Note",
        "convention" => "Convention",
        "internal-regulation" => "Règlement intérieur",
        "community-regulation" => "Règlement communautaire",
        "regulation" => "Règlement",
        "amendment-agreement" => "Avenant",
        "contract" => "Contrat",
        "agreement" => "Protocole d'accord",
        "international-agreement" => "Accord",
        "protocol" => "Protocole",
        "treaty" => "Traité",
        "charter" => "Charte",
        "uniform-act" => "Acte uniforme",
        "code" => "Code",
        "constitution" => "Constitution",
        "directive" => "Directive",
        "edict" => "Édit",
        "letter" => "Lettre",
        "arrangement" => "Arrangement",
        "notice" => "Avis",
        "council-of-ministers-report" => "Conseil des ministres",
        "communique" => "Communiqué",
        "statutes" => "Statuts",
        "procedural-act" => "Acte de procédure",
        "court-ruling" => "Arrêt",
        "court-order" => "Ordonnance",
        "judgment" => "Jugement",
        "advisory-opinion" => "Avis",
        "arbitration-award" => "Sentence arbitrale",
        "constitutional-decision" => "Décision constitutionnelle",
        "judicial-decision" => "Décision",
        _ => return None,
    })
}

/// The Work Type a finer type is a kind of (`WorkTypeCatalogue::PARENTS`).
pub fn work_type_parent(key: &str) -> Option<&'static str> {
    match key {
        "organic-law" | "framework-law" => Some("law"),
        "ministerial-order"
        | "interministerial-order"
        | "departmental-order"
        | "provincial-order" => Some("order"),
        "circular-note" => Some("circular"),
        _ => None,
    }
}

/// Whether two Work Type keys can name the same act: equal, or one is the
/// parent of the other (`arrêté` fits any `arrêté ministériel`).
pub fn work_types_compatible(a: &str, b: &str) -> bool {
    a == b || work_type_parent(a) == Some(b) || work_type_parent(b) == Some(a)
}
