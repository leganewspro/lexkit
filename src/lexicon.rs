//! Closed word lists: document kinds, relation operators, subject introducers,
//! courts and months.
//!
//! All entries are folded (lower-case, no accents). Where several kinds match
//! at one position, the longest phrase wins, so the order of a list does not
//! matter (`loi de finances rectificative` is not a `loi de finances`). Each entry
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
    // Constitutional and fundamental texts.
    kind(
        &["constitution"],
        "constitution",
        "constitution",
        Unnumbered,
    ),
    kind(
        &["loi", "constitutionnelle"],
        "loi_constitutionnelle",
        "constitutional-law",
        Legislation,
    ),
    kind(
        &["acte", "constitutionnel"],
        "acte_constitutionnel",
        "constitutional-act",
        Legislation,
    ),
    // Laws and acts with the force of law.
    kind(
        &["loi", "organique"],
        "loi_organique",
        "organic-law",
        Legislation,
    ),
    kind(&["loi-cadre"], "loi", "framework-law", Legislation),
    kind(&["loi", "cadre"], "loi", "framework-law", Legislation),
    kind(
        &["loi", "de", "finances"],
        "loi_de_finances",
        "finance-law",
        Legislation,
    ),
    kind(
        &["loi", "de", "finances", "rectificative"],
        "loi_de_finances",
        "amending-finance-law",
        Legislation,
    ),
    kind(
        &[
            "loi",
            "de",
            "financement",
            "de",
            "la",
            "securite",
            "sociale",
        ],
        "loi",
        "social-security-finance-law",
        Legislation,
    ),
    kind(
        &["loi", "d", "orientation"],
        "loi",
        "orientation-law",
        Legislation,
    ),
    kind(
        &["loi", "d", "habilitation"],
        "loi",
        "enabling-law",
        Legislation,
    ),
    kind(
        &["loi", "de", "ratification"],
        "loi",
        "ratification-law",
        Legislation,
    ),
    kind(&["loi", "ordinaire"], "loi", "ordinary-law", Legislation),
    kind(&["loi"], "loi", "law", Legislation),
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
    kind(&["acte", "uniforme"], "other", "uniform-act", Legislation),
    kind(
        &["edit", "provincial"],
        "edit",
        "provincial-edict",
        Legislation,
    ),
    kind(&["edit"], "other", "edict", Legislation),
    kind(&["code"], "other", "code", Legislation),
    // Ordinances and executive decrees.
    kind(
        &["ordonnance", "presidentielle"],
        "ordonnance",
        "presidential-ordinance",
        Legislation,
    ),
    kind(
        &["ordonnance", "du", "president", "de", "la", "republique"],
        "ordonnance",
        "presidential-ordinance",
        Legislation,
    ),
    kind(
        &["ordonnance", "d", "organisation", "judiciaire"],
        "ordonnance",
        "ordinance",
        Legislation,
    ),
    kind(
        &["ordonnance", "souveraine"],
        "ordonnance",
        "sovereign-ordinance",
        Legislation,
    ),
    kind(&["ordonnance"], "ordonnance", "ordinance", Legislation),
    kind(
        &["decret", "presidentiel"],
        "decret_presidentiel",
        "presidential-decree",
        Administrative,
    ),
    kind(
        &["decret", "du", "president", "de", "la", "republique"],
        "decret_presidentiel",
        "presidential-decree",
        Administrative,
    ),
    kind(
        &["decret", "du", "premier", "ministre"],
        "decret",
        "prime-minister-decree",
        Administrative,
    ),
    kind(
        &["decret", "en", "conseil", "d", "etat"],
        "decret",
        "decree-in-council-of-state",
        Administrative,
    ),
    kind(
        &["decret", "d", "organisation", "judiciaire"],
        "decret",
        "decree",
        Legislation,
    ),
    kind(
        &["decret", "executif"],
        "decret",
        "executive-decree",
        Administrative,
    ),
    kind(&["decret"], "decret", "decree", Legislation),
    // Orders and regulatory administrative acts.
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
        &["arrete", "du", "gouverneur", "de", "province"],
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
        &["arrete", "prefectoral"],
        "arrete_prefectoral",
        "prefectural-order",
        Administrative,
    ),
    kind(
        &["arrete", "du", "prefet"],
        "arrete_prefectoral",
        "prefectural-order",
        Administrative,
    ),
    kind(
        &["arrete", "municipal"],
        "arrete_municipal",
        "municipal-order",
        Administrative,
    ),
    kind(
        &["arrete", "communal"],
        "arrete_municipal",
        "communal-order",
        Administrative,
    ),
    kind(
        &["arrete", "du", "maire"],
        "arrete_municipal",
        "municipal-order",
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
    // Decisions, directives and administrative regulations.
    kind(
        &["decision", "presidentielle"],
        "decision",
        "presidential-decision",
        Administrative,
    ),
    kind(
        &["decision", "ministerielle"],
        "decision",
        "ministerial-decision",
        Administrative,
    ),
    kind(
        &["decision", "communautaire"],
        "other",
        "community-decision",
        Administrative,
    ),
    kind(
        &["decision", "cadre"],
        "other",
        "framework-decision",
        Administrative,
    ),
    kind(
        &["decision"],
        "decision",
        "administrative-decision",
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
        &["reglement", "europeen"],
        "other",
        "european-regulation",
        Administrative,
    ),
    kind(
        &["reglement", "d", "execution"],
        "other",
        "implementing-regulation",
        Administrative,
    ),
    kind(&["reglement"], "other", "regulation", Administrative),
    kind(
        &["directive", "europeenne"],
        "other",
        "european-directive",
        Administrative,
    ),
    kind(
        &["directive", "communautaire"],
        "other",
        "community-directive",
        Administrative,
    ),
    kind(&["directive"], "other", "directive", Administrative),
    // Instructions, circulars and service acts.
    kind(
        &["instruction", "administrative"],
        "instruction",
        "instruction",
        Administrative,
    ),
    kind(
        &["instruction", "generale"],
        "instruction",
        "general-instruction",
        Administrative,
    ),
    kind(
        &["instruction"],
        "instruction",
        "instruction",
        Administrative,
    ),
    kind(
        &["note", "circulaire"],
        "circulaire",
        "circular-note",
        Administrative,
    ),
    kind(
        &["circulaire", "ministerielle"],
        "circulaire",
        "ministerial-circular",
        Administrative,
    ),
    kind(
        &["circulaire", "interministerielle"],
        "circulaire",
        "interministerial-circular",
        Administrative,
    ),
    kind(&["circulaire"], "circulaire", "circular", Administrative),
    kind(&["note", "de", "service"], "other", "note", Administrative),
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
    kind(&["note"], "other", "note", Administrative),
    kind(&["lettre"], "other", "letter", Administrative),
    kind(&["deliberation"], "other", "deliberation", Administrative),
    kind(
        &["communique", "officiel"],
        "other",
        "communique",
        Administrative,
    ),
    kind(&["communique"], "other", "communique", Administrative),
    kind(&["avis", "au", "public"], "other", "notice", Administrative),
    // Judicial and litigation acts.
    kind(
        &["arret", "de", "la", "cour", "constitutionnelle"],
        "arret",
        "constitutional-court-ruling",
        Judicial,
    ),
    kind(
        &["arret", "de", "la", "cour", "de", "cassation"],
        "arret",
        "supreme-court-ruling",
        Judicial,
    ),
    kind(
        &["arret", "du", "conseil", "d", "etat"],
        "arret",
        "council-of-state-ruling",
        Judicial,
    ),
    kind(
        &["arret", "de", "la", "cour", "d", "appel"],
        "arret",
        "appeals-court-ruling",
        Judicial,
    ),
    kind(&["arret"], "arret", "court-ruling", Judicial),
    kind(
        &["jugement", "du", "tribunal"],
        "jugement",
        "court-judgment",
        Judicial,
    ),
    kind(&["jugement"], "jugement", "judgment", Judicial),
    kind(
        &["ordonnance", "de", "refere"],
        "ordonnance",
        "summary-order",
        Judicial,
    ),
    kind(
        &["ordonnance", "du", "juge"],
        "ordonnance",
        "judge-ordinance",
        Judicial,
    ),
    kind(
        &["decision", "du", "conseil", "constitutionnel"],
        "decision",
        "constitutional-council-decision",
        Judicial,
    ),
    // International agreements, treaties and undertakings.
    kind(
        &["protocole", "d", "accord"],
        "protocole_accord",
        "agreement",
        Agreement,
    ),
    kind(
        &["protocole", "additionnel"],
        "other",
        "additional-protocol",
        Agreement,
    ),
    kind(&["protocole"], "other", "protocol", Agreement),
    kind(
        &["accord", "cadre"],
        "accord",
        "framework-agreement",
        Agreement,
    ),
    kind(
        &["accord", "de", "cooperation"],
        "accord",
        "cooperation-agreement",
        Agreement,
    ),
    kind(&["accord"], "accord", "international-agreement", Agreement),
    kind(
        &["convention", "collective"],
        "convention",
        "collective-agreement",
        Agreement,
    ),
    kind(
        &["convention", "cadre"],
        "convention",
        "framework-convention",
        Agreement,
    ),
    kind(&["convention"], "convention", "convention", Agreement),
    kind(
        &["traite", "international"],
        "other",
        "international-treaty",
        Agreement,
    ),
    kind(&["traite"], "other", "treaty", Agreement),
    kind(&["contrat"], "contrat", "contract", Agreement),
    kind(&["avenant"], "avenant", "amendment-agreement", Agreement),
    kind(&["arrangement"], "other", "arrangement", Agreement),
    // Institutional and other acts.
    kind(&["charte"], "other", "charter", Other),
    kind(&["statuts"], "other", "statutes", Other),
    kind(
        &["conseil", "des", "ministres"],
        "other",
        "council-of-ministers-report",
        Other,
    ),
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
    // A merged act is replaced by the act that merges it.
    op(&["fusionnant"], "other", "replaces"),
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
///
/// The parser tries an operator before an introducer: « modifiant la loi n° … »
/// names a related act, and only « modifiant certaines dispositions… » with no
/// act after it opens a subject here.
pub const INTRODUCERS: &[&str] = &[
    // Attribution, organisation and regulation.
    "portant",
    "fixant",
    "instituant",
    "creant",
    "organisant",
    "reglementant",
    "reorganisant",
    "etablissant",
    "instaurant",
    "definissant",
    "encadrant",
    "reglant",
    "harmonisant",
    "unifiant",
    // Purpose.
    "visant",
    "tendant",
    "destine",
    "destinee",
    "destines",
    "destinees",
    // Modification, restructuring and extinction.
    "modifiant",
    "completant",
    "rectifiant",
    "revisant",
    "reformant",
    "abrogeant",
    "supprimant",
    "rapportant",
    "annulant",
    "prorogeant",
    "remplacant",
    "substituant",
    "renouvelant",
    "reconduisant",
    "etendant",
    "fusionnant",
    // Authorisation, grant and appointment.
    "approuvant",
    "autorisant",
    "accordant",
    "nommant",
    "conferant",
    "designant",
    "agreant",
    "octroyant",
    "attribuant",
    "habilitant",
    "allouant",
    "promulguant",
    // Regulation, injunction and derogation.
    "interdisant",
    "suspendant",
    "declarant",
    "prescrivant",
    "precisant",
    "ordonnant",
    "mettant",
    "reconnaissant",
    "determinant",
    "derogeant",
    "sanctionnant",
    "reprimant",
    "soumettant",
    "dispensant",
    "exonerant",
    "validant",
    // Supranational law.
    "transposant",
    "ratifiant",
    "interpretant",
    // Relational adjectives and past participles.
    "relatif",
    "relative",
    "relatifs",
    "relatives",
    "concernant",
    "applicable",
    "applicables",
    "pris",
    "prise",
    "prises",
    // Prepositions.
    "sur",
    "pour",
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
        "constitutional-law" => "Loi constitutionnelle",
        "constitutional-act" => "Acte constitutionnel",
        "finance-law" => "Loi de finances",
        "amending-finance-law" => "Loi de finances rectificative",
        "social-security-finance-law" => "Loi de financement de la sécurité sociale",
        "orientation-law" => "Loi d'orientation",
        "enabling-law" => "Loi d'habilitation",
        "ratification-law" => "Loi de ratification",
        "ordinary-law" => "Loi ordinaire",
        "provincial-edict" => "Édit provincial",
        "presidential-ordinance" => "Ordonnance présidentielle",
        "sovereign-ordinance" => "Ordonnance souveraine",
        "presidential-decree" => "Décret présidentiel",
        "prime-minister-decree" => "Décret du Premier ministre",
        "decree-in-council-of-state" => "Décret en Conseil d'État",
        "executive-decree" => "Décret exécutif",
        "prefectural-order" => "Arrêté préfectoral",
        "municipal-order" => "Arrêté municipal",
        "communal-order" => "Arrêté communal",
        "presidential-decision" => "Décision présidentielle",
        "ministerial-decision" => "Décision ministérielle",
        "framework-decision" => "Décision-cadre",
        "european-regulation" => "Règlement européen",
        "implementing-regulation" => "Règlement d'exécution",
        "european-directive" => "Directive européenne",
        "community-directive" => "Directive communautaire",
        "general-instruction" => "Instruction générale",
        "ministerial-circular" => "Circulaire ministérielle",
        "interministerial-circular" => "Circulaire interministérielle",
        "deliberation" => "Délibération",
        "constitutional-court-ruling" => "Arrêt de la Cour constitutionnelle",
        "supreme-court-ruling" => "Arrêt de la Cour de cassation",
        "council-of-state-ruling" => "Arrêt du Conseil d'État",
        "appeals-court-ruling" => "Arrêt de la Cour d'appel",
        "court-judgment" => "Jugement du tribunal",
        "summary-order" => "Ordonnance de référé",
        "judge-ordinance" => "Ordonnance du juge",
        "constitutional-council-decision" => "Décision du Conseil constitutionnel",
        "additional-protocol" => "Protocole additionnel",
        "framework-agreement" => "Accord-cadre",
        "cooperation-agreement" => "Accord de coopération",
        "collective-agreement" => "Convention collective",
        "framework-convention" => "Convention-cadre",
        "international-treaty" => "Traité international",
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

/// The Work Type a finer type is a kind of (`WorkTypeCatalogue::PARENTS`, extended
/// to the finer keys of this crate, which the platform does not hold yet).
pub fn work_type_parent(key: &str) -> Option<&'static str> {
    match key {
        "organic-law"
        | "framework-law"
        | "constitutional-law"
        | "finance-law"
        | "social-security-finance-law"
        | "orientation-law"
        | "enabling-law"
        | "ratification-law"
        | "ordinary-law" => Some("law"),
        "amending-finance-law" => Some("finance-law"),
        "provincial-edict" => Some("edict"),
        "presidential-ordinance" | "sovereign-ordinance" => Some("ordinance"),
        "presidential-decree"
        | "prime-minister-decree"
        | "decree-in-council-of-state"
        | "executive-decree" => Some("decree"),
        "ministerial-order"
        | "interministerial-order"
        | "departmental-order"
        | "provincial-order"
        | "prefectural-order"
        | "municipal-order"
        | "communal-order" => Some("order"),
        "presidential-decision" | "ministerial-decision" | "framework-decision" => {
            Some("administrative-decision")
        }
        "european-regulation" | "implementing-regulation" => Some("regulation"),
        "european-directive" | "community-directive" => Some("directive"),
        "general-instruction" => Some("instruction"),
        "circular-note" | "ministerial-circular" | "interministerial-circular" => Some("circular"),
        "constitutional-court-ruling"
        | "supreme-court-ruling"
        | "council-of-state-ruling"
        | "appeals-court-ruling" => Some("court-ruling"),
        "court-judgment" => Some("judgment"),
        "summary-order" | "judge-ordinance" => Some("court-order"),
        "constitutional-council-decision" => Some("judicial-decision"),
        "additional-protocol" => Some("protocol"),
        "framework-agreement" | "cooperation-agreement" => Some("international-agreement"),
        "collective-agreement" | "framework-convention" => Some("convention"),
        "international-treaty" => Some("treaty"),
        _ => None,
    }
}

fn is_ancestor(ancestor: &str, mut key: &str) -> bool {
    while let Some(parent) = work_type_parent(key) {
        if parent == ancestor {
            return true;
        }
        key = parent;
    }
    false
}

/// Whether two Work Type keys can name the same act: equal, or one is an
/// ancestor of the other (`arrêté` fits any `arrêté ministériel`, `loi` any `loi de finances rectificative`).
pub fn work_types_compatible(a: &str, b: &str) -> bool {
    a == b || is_ancestor(a, b) || is_ancestor(b, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_french_label() {
        for k in NORMATIVE_KINDS.iter().chain(JUDICIAL_KINDS) {
            assert!(work_type_label(k.work_type).is_some(), "{}", k.work_type);
        }
    }

    #[test]
    fn finer_types_fit_the_types_the_platform_holds() {
        assert!(work_types_compatible("amending-finance-law", "law"));
        assert!(work_types_compatible("order", "prefectural-order"));
        assert!(work_types_compatible(
            "constitutional-court-ruling",
            "court-ruling"
        ));
        assert!(!work_types_compatible("finance-law", "decree"));
        assert!(!work_types_compatible("presidential-decree", "ordinance"));
    }
}
