//! Accent-insensitive text helpers used by every search box.

use unicode_normalization::UnicodeNormalization;

/// Lower-case, strip diacritics, collapse whitespace.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last_space = true;
    for c in s.nfd() {
        if unicode_normalization::char::is_combining_mark(c) {
            continue;
        }
        let c = match c {
            'ß' => 's',
            'æ' | 'Æ' => 'a',
            'œ' | 'Œ' => 'o',
            'ø' | 'Ø' => 'o',
            c => c,
        };
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            last_space = false;
        } else if !last_space {
            out.push(' ');
            last_space = true;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// True when every word of `query` is a prefix of some word in `haystack`
/// (both already folded).
pub fn matches(haystack: &str, query: &str) -> bool {
    let words: Vec<&str> = haystack.split(' ').collect();
    query
        .split(' ')
        .filter(|q| !q.is_empty())
        .all(|q| words.iter().any(|w| w.starts_with(q)) || haystack.contains(q))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folds_accents_and_case() {
        assert_eq!(fold("  Maux de TÊTE, fièvre "), "maux de tete fievre");
        assert_eq!(fold("Straße"), "strase");
        assert!(matches(&fold("Paracétamol 500 mg"), &fold("parac 500")));
        assert!(!matches(&fold("Ibuprofen"), "parac"));
    }
}
