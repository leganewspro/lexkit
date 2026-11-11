//! Work Types of the platform: their French names and the types they are kinds of.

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
        "constitutional-act" => Some("constitution"),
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

/// The Work Types the platform holds (`work_types.taxonomy`, 61 rows). A finer
/// key of this crate reaches one of them through `work_type_parent`, so the
/// index can compare it with the type a Work is filed under.
pub const PLATFORM_WORK_TYPES: &[&str] = &[
    "administrative-decision",
    "administrative-roll",
    "advisory-opinion",
    "agreement",
    "amendment-agreement",
    "annulment-appeal",
    "arbitration-award",
    "arrangement",
    "attribution-conflicts-roll",
    "charter",
    "circular",
    "civil-roll",
    "code",
    "code-of-conduct",
    "communique",
    "community-decision",
    "community-regulation",
    "constitution",
    "constitutional-decision",
    "constitutional-roll",
    "contract",
    "convention",
    "council-of-ministers-report",
    "court-order",
    "court-ruling",
    "covenant",
    "criminal-roll",
    "declaration",
    "decree",
    "decree-law",
    "deliberation",
    "directive",
    "edict",
    "form",
    "instruction",
    "internal-regulation",
    "international-agreement",
    "interpretation-roll",
    "judgment",
    "judicial-decision",
    "law",
    "letter",
    "motion",
    "note",
    "notice",
    "order",
    "ordinance",
    "ordinance-law",
    "procedural-act",
    "protocol",
    "recommendation",
    "referendum-litigation-roll",
    "regulation",
    "resolution",
    "review-roll",
    "service-order",
    "statutes",
    "summary-orders-appeal-roll",
    "summary-orders-roll",
    "treaty",
    "uniform-act",
];

/// The key itself or its nearest ancestor that the platform holds.
pub fn held_work_type(key: &str) -> Option<&'static str> {
    let mut k = key;
    loop {
        if let Some(held) = PLATFORM_WORK_TYPES.iter().find(|h| **h == k) {
            return Some(held);
        }
        k = work_type_parent(k)?;
    }
}
