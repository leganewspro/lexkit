//! Plural and singular of nouns.

use super::{ambiguous, check, lookup, replace_ending, Error};

/// Plurals that follow no ending rule.
const IRREGULAR_PLURALS: &[(&str, &str)] = &[
    ("monsieur", "messieurs"),
    ("madame", "mesdames"),
    ("mademoiselle", "mesdemoiselles"),
    ("monseigneur", "messeigneurs"),
    ("bonhomme", "bonshommes"),
    ("gentilhomme", "gentilshommes"),
    ("bétail", "bestiaux"),
];

/// Nouns with two accepted plurals, by sense or by usage.
const EITHER_PLURAL: &[(&str, &[&str])] = &[
    ("œil", &["yeux", "œils"]),
    ("ciel", &["cieux", "ciels"]),
    ("aïeul", &["aïeux", "aïeuls"]),
    ("ail", &["ails", "aulx"]),
    ("idéal", &["idéaux", "idéals"]),
    ("final", &["finals", "finaux"]),
    ("val", &["vals", "vaux"]),
];

/// Nouns in `-ail` whose plural is `-aux`.
const AIL_TO_AUX: &[&str] = &[
    "bail",
    "corail",
    "émail",
    "fermail",
    "gemmail",
    "soupirail",
    "travail",
    "vantail",
    "ventail",
    "vitrail",
];

/// Nouns in `-al` whose plural adds `s`.
const AL_WITH_S: &[&str] = &[
    "aval",
    "bal",
    "goal",
    "pascal",
    "cal",
    "carnaval",
    "cérémonial",
    "chacal",
    "choral",
    "festival",
    "gavial",
    "mistral",
    "narval",
    "nopal",
    "pal",
    "récital",
    "régal",
    "rorqual",
    "santal",
    "serval",
    "sisal",
    "étal",
];

/// Nouns in `-au` or `-eu` whose plural adds `s`.
const AU_EU_WITH_S: &[&str] = &[
    "landau",
    "sarrau",
    "unau",
    "bleu",
    "émeu",
    "pneu",
    "enfeu",
    "richelieu",
];

/// Nouns in `-ou` whose plural adds `x`.
const OU_WITH_X: &[&str] = &[
    "bijou", "caillou", "chou", "genou", "hibou", "joujou", "pou", "ripou",
];

/// Nouns in `-au` (not `-eau`) whose plural `-aux` reads like one in `-al`.
const AU_SINGULARS: &[&str] = &[
    "aloyau",
    "boyau",
    "étau",
    "fléau",
    "gluau",
    "gruau",
    "hoyau",
    "joyau",
    "noyau",
    "préau",
    "tuyau",
    "unau",
    "landau",
    "sarrau",
    "bacalau",
    "esquimau",
    "matériau",
];

/// Nouns in `-eu` whose plural is `-eux`. Another word in `-eux` is a
/// singular (`amoureux`, `ambitieux`).
const EU_SINGULARS: &[&str] = &[
    "adieu", "aveu", "boutefeu", "camaïeu", "cheveu", "désaveu", "dieu", "enjeu", "épieu",
    "essieu", "feu", "jeu", "lieu", "milieu", "moyeu", "neveu", "pieu", "vœu",
];

/// Nouns in `-ai` and `-oi`. Another word in `-ais` or `-ois` is a singular,
/// most often the name of a people (`congolais`, `chinois`).
const AI_OI_SINGULARS: &[&str] = &[
    "balai",
    "bai",
    "chai",
    "déblai",
    "délai",
    "essai",
    "étai",
    "geai",
    "minerai",
    "quai",
    "remblai",
    "aloi",
    "beffroi",
    "convoi",
    "désarroi",
    "effroi",
    "émoi",
    "emploi",
    "envoi",
    "loi",
    "octroi",
    "paroi",
    "pourvoi",
    "renvoi",
    "roi",
    "tournoi",
    "réemploi",
    "chamoi",
];

/// Latin plurals that French keeps (`des maxima`).
const LATIN_PLURALS: &[(&str, &str)] = &[
    ("maxima", "maximum"),
    ("minima", "minimum"),
    ("optima", "optimum"),
    ("corpora", "corpus"),
    ("loci", "locus"),
];

/// Nouns written the same in the singular and the plural that end in `-s`,
/// `-x` or `-z` (`le recours`, `les recours`).
const UNCHANGED: &[&str] = &[
    // -as, -os
    "amas",
    "anchois",
    "as",
    "atlas",
    "bas",
    "bras",
    "canevas",
    "cas",
    "chaos",
    "clos",
    "compas",
    "cosmos",
    "débarras",
    "dos",
    "embarras",
    "enclos",
    "fracas",
    "glas",
    "gras",
    "haras",
    "héros",
    "lilas",
    "mas",
    "matelas",
    "propos",
    "repas",
    "tas",
    "tracas",
    "verglas",
    // -ais, -ois
    "biais",
    "bois",
    "bourgeois",
    "chamois",
    "dais",
    "engrais",
    "fois",
    "frais",
    "harnais",
    "hautbois",
    "marais",
    "mois",
    "palais",
    "patois",
    "pois",
    "putois",
    "rabais",
    "relais",
    "buis",
    "chasselas",
    "contrebas",
    "couscous",
    "dévers",
    "entrelacs",
    "lys",
    "maïs",
    "mars",
    "mets",
    "moins",
    "mors",
    // -is
    "abatis",
    "acquis",
    "admis",
    "avis",
    "brebis",
    "bris",
    "cannabis",
    "cassis",
    "châssis",
    "colis",
    "coloris",
    "commis",
    "compromis",
    "croquis",
    "débris",
    "devis",
    "glacis",
    "gris",
    "huis",
    "indécis",
    "iris",
    "lambris",
    "lavis",
    "logis",
    "mépris",
    "paradis",
    "parvis",
    "maquis",
    "marquis",
    "mâchicoulis",
    "métis",
    "oasis",
    "permis",
    "puits",
    "radis",
    "rubis",
    "souris",
    "tamis",
    "tapis",
    "taudis",
    "torchis",
    "vernis",
    // -us
    "abus",
    "anticorps",
    "autobus",
    "blockhaus",
    "caucus",
    "cens",
    "contrepoids",
    "cumulus",
    "lotus",
    "lupus",
    "minibus",
    "mucus",
    "oculus",
    "omnibus",
    "blocus",
    "bonus",
    "bus",
    "cactus",
    "campus",
    "consensus",
    "corpus",
    "cosinus",
    "cursus",
    "détritus",
    "hiatus",
    "humus",
    "infarctus",
    "intrus",
    "jus",
    "lapsus",
    "locus",
    "minus",
    "obus",
    "processus",
    "prospectus",
    "pus",
    "rébus",
    "refus",
    "rhésus",
    "sinus",
    "talus",
    "terminus",
    "virus",
    // other -s, -x, -z
    "concours",
    "corps",
    "cours",
    "dedans",
    "dehors",
    "dessous",
    "dessus",
    "discours",
    "envers",
    "fonds",
    "gars",
    "laps",
    "legs",
    "parcours",
    "pays",
    "poids",
    "recours",
    "remords",
    "rebours",
    "secours",
    "temps",
    "univers",
    "velours",
    "chaux",
    "faux",
    "époux",
    "choix",
    "prix",
    "taux",
    "houx",
    "toux",
    "courroux",
    "flux",
    "afflux",
    "reflux",
    "influx",
    "nez",
    "riz",
    "gaz",
];

/// Nouns that never take a plural mark: musical notes, letters' names and
/// other words used as nouns (`les oui`, `les do`).
const INVARIABLE_NOUNS: &[&str] = &[
    "do", "ré", "mi", "fa", "sol", "la", "si", "ut", "oui", "non", "credo", "sept", "huit",
];

/// Words that never take the plural at the start of a compound: prepositions,
/// adverbs and prefixes (`sous-section` → `sous-sections`).
const INVARIABLE_PREFIXES: &[&str] = &[
    "sous", "sur", "avant", "après", "arrière", "contre", "entre", "hors", "non", "vice", "ex",
    "quasi", "mi", "semi", "demi", "mini", "maxi", "anti", "auto", "néo", "pré", "post", "pro",
    "co", "inter", "intra", "extra", "ultra", "super", "micro", "macro", "multi", "pseudo", "haut",
    "presque",
];

/// The plural of a noun given in the singular.
pub fn noun_plural(singular: &str) -> Result<String, Error> {
    check(singular)?;
    let s = singular;
    if let Some(p) = lookup(IRREGULAR_PLURALS, s) {
        return Ok(p.to_owned());
    }
    if let Some((_, candidates)) = EITHER_PLURAL.iter().find(|(w, _)| *w == s) {
        return Err(ambiguous(s, candidates));
    }
    if let Some((first, rest)) = s.split_once('-') {
        if INVARIABLE_PREFIXES.contains(&first) {
            return Ok(format!("{first}-{}", noun_plural(rest)?));
        }
        return Err(Error::Compound(s.to_owned()));
    }
    let p = if s.ends_with(['s', 'x', 'z'])
        || s.chars().count() == 1
        || INVARIABLE_NOUNS.contains(&s)
    {
        s.to_owned()
    } else if s.ends_with("ail") {
        if AIL_TO_AUX.contains(&s) {
            replace_ending(s, "ail", "aux")
        } else {
            format!("{s}s")
        }
    } else if s.ends_with("al") {
        if AL_WITH_S.contains(&s) {
            format!("{s}s")
        } else {
            replace_ending(s, "al", "aux")
        }
    } else if s.ends_with("au") || s.ends_with("eu") || s.ends_with("œu") {
        if AU_EU_WITH_S.contains(&s) {
            format!("{s}s")
        } else {
            format!("{s}x")
        }
    } else if s.ends_with("ou") {
        if OU_WITH_X.contains(&s) {
            format!("{s}x")
        } else {
            format!("{s}s")
        }
    } else {
        format!("{s}s")
    };
    Ok(p)
}

/// The singular of a noun given in the plural. A word that does not read as a
/// plural is returned as it is.
pub fn noun_singular(plural: &str) -> Result<String, Error> {
    check(plural)?;
    let p = plural;
    if let Some((s, _)) = IRREGULAR_PLURALS.iter().find(|(_, pl)| *pl == p) {
        return Ok((*s).to_owned());
    }
    if let Some((s, _)) = EITHER_PLURAL
        .iter()
        .find(|(_, candidates)| candidates.contains(&p))
    {
        return Ok((*s).to_owned());
    }
    if UNCHANGED.contains(&p) || p.ends_with("ès") || INVARIABLE_NOUNS.contains(&p) {
        return Ok(p.to_owned());
    }
    if let Some(s) = lookup(LATIN_PLURALS, p) {
        return Ok(s.to_owned());
    }
    if p.ends_with("ais") || p.ends_with("ois") {
        let stem = &p[..p.len() - 1];
        return Ok(if AI_OI_SINGULARS.iter().any(|w| stem.ends_with(w)) {
            stem
        } else {
            p
        }
        .to_owned());
    }
    if let Some((first, rest)) = p.split_once('-') {
        if INVARIABLE_PREFIXES.contains(&first) {
            return Ok(format!("{first}-{}", noun_singular(rest)?));
        }
        return Err(Error::Compound(p.to_owned()));
    }
    if let Some(stem) = p.strip_suffix("eaux") {
        return Ok(format!("{stem}eau"));
    }
    if let Some(stem) = p.strip_suffix("aux") {
        let ail = format!("{stem}ail");
        let au = format!("{stem}au");
        if AIL_TO_AUX.contains(&ail.as_str()) {
            return Ok(ail);
        }
        if AU_SINGULARS.contains(&au.as_str()) {
            return Ok(au);
        }
        return Ok(format!("{stem}al"));
    }
    if let Some(stem) = p.strip_suffix('x') {
        // `tableaux`, `feux`, `vœux`, `bijoux`; another `-x` is a singular.
        let reads_as_plural = stem.ends_with("au")
            || stem.ends_with("œu")
            || EU_SINGULARS.iter().any(|eu| stem.ends_with(eu))
            || OU_WITH_X.contains(&stem);
        return Ok(if reads_as_plural { stem } else { p }.to_owned());
    }
    if let Some(stem) = p.strip_suffix('s') {
        // A word in `-ss` (`stress`) is already a singular.
        if stem.ends_with('s') || stem.is_empty() {
            return Ok(p.to_owned());
        }
        return Ok(stem.to_owned());
    }
    Ok(p.to_owned())
}
