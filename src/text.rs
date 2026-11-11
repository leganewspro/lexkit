//! Code-point indexed view of a title, with an aligned folded copy.
//!
//! Every position in this crate is an index into `chars`, never a byte
//! offset, so spans match the specification's offsets directly (section 3).
//! The folded copy has exactly one char per original char, so a match found
//! in the folded copy is a span of the original title.

/// Lower-case and strip French accents, one char in, one char out,
/// so the folded copy stays aligned with the original.
pub fn fold_char(c: char) -> char {
    let l = c.to_lowercase().next().unwrap_or(c);
    match l {
        'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
        'ç' => 'c',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'í' => 'i',
        'ô' | 'ö' | 'ó' => 'o',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'ÿ' => 'y',
        'œ' => 'o',
        'æ' => 'a',
        '’' | 'ʼ' | '‘' | '`' | '´' => '\'',
        'º' => '°',
        '\u{00A0}' | '\u{202F}' | '\u{2009}' => ' ',
        other => other,
    }
}

/// A combining accent of a decomposed title (`e` + U+0301). It belongs to
/// the letter before it and is ignored when words are compared.
pub fn is_combining(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}')
}

pub fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’' | 'ʼ' | '‘')
}

fn is_letter(c: char) -> bool {
    c.is_alphabetic() || is_combining(c)
}

#[derive(Debug, Clone)]
pub struct Word {
    pub start: usize,
    pub end: usize,
    pub folded: String,
}

/// A title or a statement, held as code points with its folded copy.
#[derive(Debug, Clone)]
pub struct Text {
    pub chars: Vec<char>,
    pub fold: Vec<char>,
}

impl Text {
    pub fn new(s: &str) -> Self {
        let chars: Vec<char> = s.chars().collect();
        let fold = chars.iter().map(|&c| fold_char(c)).collect();
        Text { chars, fold }
    }

    pub fn len(&self) -> usize {
        self.chars.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    pub fn at(&self, i: usize) -> Option<char> {
        self.chars.get(i).copied()
    }

    pub fn slice(&self, s: usize, e: usize) -> String {
        self.chars[s..e].iter().collect()
    }

    /// The folded text of `[s, e)`, without combining accents.
    pub fn folded(&self, s: usize, e: usize) -> String {
        self.fold[s..e]
            .iter()
            .filter(|c| !is_combining(**c))
            .collect()
    }

    /// The whole folded copy, as one string, with a map from its byte
    /// offsets back to code-point positions. Regex matching runs on it.
    pub fn folded_with_offsets(&self) -> (String, Vec<usize>) {
        let mut s = String::with_capacity(self.len());
        let mut map = Vec::with_capacity(self.len() + 1);
        for (i, c) in self.fold.iter().enumerate() {
            for _ in 0..c.len_utf8() {
                map.push(i);
            }
            s.push(*c);
        }
        map.push(self.len());
        (s, map)
    }

    pub fn skip_ws(&self, mut i: usize) -> usize {
        while i < self.len() && self.chars[i].is_whitespace() {
            i += 1;
        }
        i
    }

    /// Skip whitespace and light separators (`,` `:` `;` `-`).
    pub fn skip_ws_punct(&self, mut i: usize) -> usize {
        while i < self.len()
            && (self.chars[i].is_whitespace()
                || matches!(self.chars[i], ',' | ':' | ';' | '-' | '–' | '—'))
        {
            i += 1;
        }
        i
    }

    /// End of the run of non-whitespace characters starting at `i`.
    pub fn run_end(&self, mut i: usize) -> usize {
        while i < self.len() && !self.chars[i].is_whitespace() {
            i += 1;
        }
        i
    }

    /// Trim trailing whitespace before `e`.
    pub fn trim_end(&self, s: usize, mut e: usize) -> usize {
        while e > s && self.chars[e - 1].is_whitespace() {
            e -= 1;
        }
        e
    }

    /// Trim trailing whitespace and light separators before `e`.
    pub fn trim_end_punct(&self, s: usize, mut e: usize) -> usize {
        while e > s
            && (self.chars[e - 1].is_whitespace()
                || matches!(self.chars[e - 1], ',' | ':' | ';' | '-' | '–' | '—'))
        {
            e -= 1;
        }
        e
    }

    /// End of the word starting at `i`. A word is a run of letters, with
    /// inner hyphens (`ordonnance-loi`, `sous-traitance`). `i` must be a
    /// word start: not preceded by a letter or digit.
    pub fn word_end(&self, i: usize) -> Option<usize> {
        let c = self.at(i)?;
        if !c.is_alphabetic() {
            return None;
        }
        if i > 0 && (self.chars[i - 1].is_alphanumeric() || is_combining(self.chars[i - 1])) {
            return None;
        }
        let mut j = i + 1;
        while j < self.len() {
            let c = self.chars[j];
            let inner_hyphen = c == '-' && self.at(j + 1).is_some_and(|d| d.is_alphabetic());
            if is_letter(c) || inner_hyphen {
                j += 1;
            } else {
                break;
            }
        }
        Some(j)
    }

    /// Up to `n` consecutive words from `i`, separated by whitespace or an
    /// elision apostrophe (`l'Arrêté` gives `l`, `arrete`). Stops at punctuation.
    pub fn words_from(&self, i: usize, n: usize) -> Vec<Word> {
        let mut out = Vec::new();
        let mut p = self.skip_ws(i);
        while out.len() < n {
            let Some(e) = self.word_end(p) else { break };
            out.push(Word {
                start: p,
                end: e,
                folded: self.folded(p, e),
            });
            match self.at(e) {
                Some(c) if is_apostrophe(c) => p = e + 1,
                _ => {
                    let q = self.skip_ws(e);
                    if q == e {
                        break;
                    }
                    p = q;
                }
            }
        }
        out
    }

    /// If the folded words at `i` equal `phrase`, the end of the last word.
    pub fn match_phrase(&self, i: usize, phrase: &[&str]) -> Option<usize> {
        let ws = self.words_from(i, phrase.len());
        if ws.len() == phrase.len() && ws.iter().zip(phrase).all(|(w, p)| w.folded == *p) {
            ws.last().map(|w| w.end)
        } else {
            None
        }
    }

    pub fn word_is(&self, i: usize, w: &str) -> Option<usize> {
        self.match_phrase(i, &[w])
    }

    /// First index at or after `from` where the folded text equals `needle`.
    pub fn find_folded(&self, from: usize, needle: &str) -> Option<usize> {
        let n: Vec<char> = needle.chars().collect();
        if n.is_empty() || self.len() < n.len() || from > self.len() - n.len() {
            return None;
        }
        (from..=self.len() - n.len()).find(|&i| self.fold[i..i + n.len()] == n[..])
    }

    pub fn starts_with_folded(&self, at: usize, needle: &str) -> bool {
        let n: Vec<char> = needle.chars().collect();
        at + n.len() <= self.len() && self.fold[at..at + n.len()] == n[..]
    }

    /// Start positions of every word, in order.
    pub fn word_starts(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.len()).filter(|&i| self.word_end(i).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_keeps_alignment() {
        let t = Text::new("Arrêté Œuvre");
        assert_eq!(t.chars.len(), t.fold.len());
        assert_eq!(t.folded(0, 6), "arrete");
    }

    #[test]
    fn decomposed_accents_still_match_words() {
        // "Arrête" with e + U+0302 and e + U+0301.
        let t = Text::new("Arre\u{0302}te\u{0301} ministe\u{0301}riel n°");
        assert_eq!(t.match_phrase(0, &["arrete", "ministeriel"]), Some(21));
    }

    #[test]
    fn elision_splits_words() {
        let t = Text::new("l'Arrêté ministériel n°");
        let w: Vec<String> = t.words_from(0, 3).into_iter().map(|w| w.folded).collect();
        assert_eq!(w, vec!["l", "arrete", "ministeriel"]);
    }

    #[test]
    fn hyphenated_word_is_one_word() {
        let t = Text::new("Ordonnance-loi n° 1");
        assert_eq!(t.match_phrase(0, &["ordonnance-loi"]), Some(14));
    }

    #[test]
    fn folded_offsets_map_back_to_code_points() {
        let t = Text::new("Arrêté abrogé par");
        let (s, map) = t.folded_with_offsets();
        let b = s.find("par").unwrap();
        assert_eq!(map[b], 14);
    }
}
