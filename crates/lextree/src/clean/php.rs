//! The few PHP string functions whose exact behaviour the cleanup rules depend on.
//!
//! The rules were written and measured in PHP on the platform, and a Working Text must not change when the same rules
//! run here. `trim` without a character list strips `" \t\n\r\0\x0B"` and nothing else: a no-break space is text.
//! `mb_strimwidth` cuts by display width, where an East Asian wide character counts two. `(int)` reads the ASCII digits
//! a string starts with.

const TRIM: [char; 6] = [' ', '\t', '\n', '\r', '\0', '\x0B'];

/// `trim($s)`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(TRIM)
}

/// `ltrim($s)`.
pub fn ltrim(s: &str) -> &str {
    s.trim_start_matches(TRIM)
}

/// `(int) $s` for a string of digits: the leading ASCII digits, or 0.
pub fn int(s: &str) -> u64 {
    let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(0)
}

/// `mb_strwidth` of one character.
fn width(c: char) -> usize {
    let c = c as u32;
    let wide = (0x1100..=0x115F).contains(&c)
        || (0x2E80..=0xA4CF).contains(&c) && c != 0x303F
        || (0xAC00..=0xD7A3).contains(&c)
        || (0xF900..=0xFAFF).contains(&c)
        || (0xFE30..=0xFE4F).contains(&c)
        || (0xFF00..=0xFF60).contains(&c)
        || (0xFFE0..=0xFFE6).contains(&c)
        || (0x1F300..=0x1F64F).contains(&c)
        || (0x1F900..=0x1F9FF).contains(&c)
        || (0x20000..=0x2FFFD).contains(&c)
        || (0x30000..=0x3FFFD).contains(&c);
    if wide {
        2
    } else {
        1
    }
}

/// `mb_strimwidth($s, 0, $limit, $marker)`: the string when it fits, else as many characters as fit with the marker.
pub fn strimwidth(s: &str, limit: usize, marker: &str) -> String {
    let total: usize = s.chars().map(width).sum();
    if total <= limit {
        return s.to_string();
    }
    let room = limit.saturating_sub(marker.chars().map(width).sum());
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        if used + width(c) > room {
            break;
        }
        used += width(c);
        out.push(c);
    }
    out.push_str(marker);
    out
}

/// `mb_substr($s, -$n)`: the last `n` characters.
pub fn last_chars(s: &str, n: usize) -> &str {
    let count = s.chars().count();
    if count <= n {
        return s;
    }
    let skip = s.char_indices().nth(count - n).map_or(s.len(), |(i, _)| i);
    &s[skip..]
}

/// `mb_substr($s, 0, $n)`: the first `n` characters.
pub fn first_chars(s: &str, n: usize) -> &str {
    let end = s.char_indices().nth(n).map_or(s.len(), |(i, _)| i);
    &s[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_keeps_a_no_break_space() {
        assert_eq!(trim(" \u{a0}a\t\n"), "\u{a0}a");
    }

    #[test]
    fn strimwidth_cuts_with_the_marker_inside_the_limit() {
        assert_eq!(strimwidth("abcdef", 4, "…"), "abc…");
        assert_eq!(strimwidth("abcd", 4, "…"), "abcd");
        assert_eq!(strimwidth("-----------------", 12, ""), "------------");
    }

    #[test]
    fn int_reads_leading_ascii_digits() {
        assert_eq!(int("0012"), 12);
        assert_eq!(int("١"), 0);
    }

    #[test]
    fn substrings_count_characters() {
        assert_eq!(last_chars("éàù", 2), "àù");
        assert_eq!(first_chars("éàù", 2), "éà");
        assert_eq!(last_chars("ab", 20), "ab");
    }
}
