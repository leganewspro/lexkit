//! Gender and number of adjectives and past participles.

use super::{ambiguous, check, lookup, replace_ending, Error};

/// The four forms of an adjective or a past participle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forms {
    pub masculine_singular: String,
    pub feminine_singular: String,
    pub masculine_plural: String,
    pub feminine_plural: String,
}

impl Forms {
    /// The distinct forms, masculine singular first.
    pub fn distinct(&self) -> Vec<&str> {
        let mut forms: Vec<&str> = Vec::with_capacity(4);
        for form in [
            &self.masculine_singular,
            &self.feminine_singular,
            &self.masculine_plural,
            &self.feminine_plural,
        ] {
            if !forms.contains(&form.as_str()) {
                forms.push(form);
            }
        }
        forms
    }
}

/// The four forms of an adjective or a past participle given in the
/// masculine singular (`public` → `publique`, `publics`, `publiques`).
pub fn adjective(masculine: &str) -> Result<Forms, Error> {
    if INVARIABLE.contains(&masculine) {
        return Ok(Forms {
            masculine_singular: masculine.to_owned(),
            feminine_singular: masculine.to_owned(),
            masculine_plural: masculine.to_owned(),
            feminine_plural: masculine.to_owned(),
        });
    }
    let feminine_singular = feminine(masculine)?;
    let masculine_plural = masculine_plural(masculine)?;
    let feminine_plural = plural_of_feminine(&feminine_singular);
    Ok(Forms {
        masculine_singular: masculine.to_owned(),
        feminine_singular,
        masculine_plural,
        feminine_plural,
    })
}

/// Feminines that follow no ending rule.
const IRREGULAR_FEMININES: &[(&str, &str)] = &[
    ("beau", "belle"),
    ("nouveau", "nouvelle"),
    ("jumeau", "jumelle"),
    ("fou", "folle"),
    ("mou", "molle"),
    ("vieux", "vieille"),
    ("blanc", "blanche"),
    ("franc", "franche"),
    ("sec", "sèche"),
    ("grec", "grecque"),
    ("frais", "fraîche"),
    ("doux", "douce"),
    ("roux", "rousse"),
    ("faux", "fausse"),
    ("préfix", "préfixe"),
    ("bénin", "bénigne"),
    ("malin", "maligne"),
    ("long", "longue"),
    ("oblong", "oblongue"),
    ("favori", "favorite"),
    ("coi", "coite"),
    ("tiers", "tierce"),
    ("gentil", "gentille"),
    ("nul", "nulle"),
    ("bref", "brève"),
    ("exprès", "expresse"),
    ("dû", "due"),
    ("mû", "mue"),
    ("crû", "crue"),
    ("absous", "absoute"),
    ("dissous", "dissoute"),
    ("résous", "résoute"),
    ("hébreu", "hébraïque"),
    ("andalou", "andalouse"),
    ("paysan", "paysanne"),
    ("rouan", "rouanne"),
    ("valaisan", "valaisanne"),
    ("sot", "sotte"),
    ("vieillot", "vieillotte"),
    ("pâlot", "pâlotte"),
    ("boulot", "boulotte"),
    ("maigriot", "maigriotte"),
    ("chérot", "chérotte"),
    ("enchanteur", "enchanteresse"),
    ("vengeur", "vengeresse"),
    ("pécheur", "pécheresse"),
    ("maître", "maîtresse"),
    ("traître", "traîtresse"),
    ("détenteur", "détentrice"),
    ("inventeur", "inventrice"),
    ("émetteur", "émettrice"),
    ("transmetteur", "transmettrice"),
];

/// Adjectives that do not vary: colours named after a thing (`cerise`,
/// `marron`) and borrowed words (`standard`, `chic`).
const INVARIABLE: &[&str] = &[
    "acajou",
    "audio",
    "bien",
    "bordeaux",
    "brique",
    "café",
    "cannelle",
    "caramel",
    "carotte",
    "cerise",
    "chamois",
    "chic",
    "chocolat",
    "citron",
    "cool",
    "corail",
    "crème",
    "design",
    "émeraude",
    "express",
    "extra",
    "garance",
    "grenat",
    "kaki",
    "marron",
    "maxi",
    "mini",
    "nickel",
    "noisette",
    "ocre",
    "off",
    "olive",
    "orange",
    "paille",
    "pastel",
    "photo",
    "pop",
    "prune",
    "punk",
    "rasoir",
    "record",
    "rétro",
    "rock",
    "rouille",
    "sable",
    "safran",
    "saumon",
    "standard",
    "super",
    "tabac",
    "techno",
    "turquoise",
    "vidéo",
    "zen",
];

/// Adjectives in `-s` that double the consonant (`bas` → `basse`).
const DOUBLED_S: &[&str] = &["bas", "gras", "las", "épais", "gros", "métis", "profès"];

/// Adjectives in `-et` that take a grave accent (`complet` → `complète`).
const GRAVE_ET: &[&str] = &[
    "complet",
    "incomplet",
    "concret",
    "désuet",
    "discret",
    "indiscret",
    "inquiet",
    "replet",
    "secret",
];

/// Adjectives in `-eur` whose feminine adds `e` (comparatives and a few others).
const EUR_WITH_E: &[&str] = &[
    "majeur",
    "mineur",
    "meilleur",
    "supérieur",
    "inférieur",
    "antérieur",
    "postérieur",
    "extérieur",
    "intérieur",
    "ultérieur",
    "citérieur",
    "prieur",
];

/// Masculine plurals in `-al` that add `s` (`banal` → `banals`).
const AL_WITH_S: &[&str] = &[
    "banal",
    "bancal",
    "fatal",
    "natal",
    "naval",
    "tonal",
    "atonal",
    "fractal",
    "cérémonial",
    "jovial",
    "prénatal",
    "néonatal",
    "postnatal",
    "périnatal",
];

/// Masculine plurals in `-al` with two accepted forms.
const AL_EITHER: &[&str] = &[
    "idéal", "final", "glacial", "austral", "boréal", "causal", "pascal", "marial",
];

/// The feminine singular of an adjective or a past participle.
pub fn feminine(masculine: &str) -> Result<String, Error> {
    check(masculine)?;
    if masculine.contains('-') {
        return Err(Error::Compound(masculine.to_owned()));
    }
    let m = masculine;
    if let Some(f) = lookup(IRREGULAR_FEMININES, m) {
        return Ok(f.to_owned());
    }
    if INVARIABLE.contains(&m) {
        return Ok(m.to_owned());
    }
    if DOUBLED_S.contains(&m) {
        return Ok(format!("{m}se"));
    }
    if GRAVE_ET.contains(&m) {
        return Ok(replace_ending(m, "et", "ète"));
    }
    if EUR_WITH_E.contains(&m) {
        return Ok(format!("{m}e"));
    }
    // Borrowed endings keep their form (`inca`, `rétro`, `sexy`, `maximum`,
    // `viking`, `punk`).
    let borrowed = m.ends_with(['a', 'o', 'y', 'g', 'k']) || m.ends_with("um") || m.ends_with("or");
    let f = if m.ends_with('e') || borrowed {
        m.to_owned()
    } else if m.ends_with("gu") {
        // `aigu` → `aiguë`
        format!("{m}ë")
    } else if m.ends_with("er") {
        replace_ending(m, "er", "ère")
    } else if ["ateur", "cteur", "pteur", "iteur", "uteur", "oteur"]
        .iter()
        .any(|ending| m.ends_with(ending))
    {
        // `créateur` → `créatrice`, `moteur` → `motrice`
        replace_ending(m, "teur", "trice")
    } else if m.ends_with("eur") {
        replace_ending(m, "eur", "euse")
    } else if m.ends_with("eux") {
        replace_ending(m, "eux", "euse")
    } else if m.ends_with('x') {
        replace_ending(m, "x", "se")
    } else if m.ends_with('f') {
        replace_ending(m, "f", "ve")
    } else if m.ends_with("el") || m.ends_with("eil") {
        format!("{m}le")
    } else if m.ends_with("en") || m.ends_with("on") {
        // `ancien` → `ancienne`, `bon` → `bonne`
        format!("{m}ne")
    } else if m.ends_with("et") {
        format!("{m}te")
    } else if m.ends_with('c') {
        replace_ending(m, "c", "que")
    } else if m.ends_with("eau") {
        replace_ending(m, "eau", "elle")
    } else {
        format!("{m}e")
    };
    Ok(f)
}

/// The masculine plural of an adjective or a past participle.
pub fn masculine_plural(masculine: &str) -> Result<String, Error> {
    check(masculine)?;
    if masculine.contains('-') {
        return Err(Error::Compound(masculine.to_owned()));
    }
    let m = masculine;
    if AL_EITHER.contains(&m) {
        let s = format!("{m}s");
        let aux = replace_ending(m, "al", "aux");
        return Err(ambiguous(m, &[&s, &aux]));
    }
    let p = if m.ends_with(['s', 'x']) || INVARIABLE.contains(&m) {
        m.to_owned()
    } else if m.ends_with("eau") || m == "hébreu" {
        format!("{m}x")
    } else if m.ends_with("al") && !AL_WITH_S.contains(&m) {
        replace_ending(m, "al", "aux")
    } else {
        format!("{m}s")
    };
    Ok(p)
}

/// `publique` → `publiques`. A feminine ends in `e` or in `ë`, save the few
/// irregular ones that end in `s` or `x`.
fn plural_of_feminine(feminine: &str) -> String {
    if feminine.ends_with(['s', 'x']) {
        feminine.to_owned()
    } else {
        format!("{feminine}s")
    }
}
