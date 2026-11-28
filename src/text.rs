//! Text helpers.

/// Lower-cases `s` and joins its alphanumeric words with `-`.
///
/// `"Hello, World!"` becomes `"hello-world"`. Common Latin accented letters
/// are folded to ASCII, so `"Café Déjà Vu"` becomes `"cafe-deja-vu"`.
pub fn slugify(s: &str) -> String {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| {
            w.to_lowercase()
                .chars()
                .map(fold_accent)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("-")
}

/// Maps a lower-case accented Latin letter to its plain ASCII letter.
fn fold_accent(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        _ => c,
    }
}

/// Counts the words in `s`, split on whitespace.
pub fn word_count(s: &str) -> usize {
    s.split_whitespace().count()
}

/// Shortens `s` to at most `max_chars` characters, ending in `…` when cut.
///
/// `truncate("héllo", 4)` becomes `"hél…"`. With `max_chars == 0` a non-empty
/// `s` becomes `""`.
pub fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }
    let mut out: String = s.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_joins_words() {
        assert_eq!(slugify("Hello, World!"), "hello-world");
    }

    #[test]
    fn slugify_folds_accents() {
        assert_eq!(slugify("Café Déjà Vu"), "cafe-deja-vu");
        assert_eq!(slugify("ÀÉÎÕÜ çñý ÿ Ç"), "aeiou-cny-y-c");
    }

    #[test]
    fn word_count_counts_words() {
        assert_eq!(word_count("one two three"), 3);
    }

    #[test]
    fn word_count_splits_on_any_whitespace() {
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count("a  b"), 2);
        assert_eq!(word_count("a \t b\n"), 2);
    }

    #[test]
    fn truncate_counts_chars_not_bytes() {
        assert_eq!(truncate("héllo", 5), "héllo");
        assert_eq!(truncate("héllo", 10), "héllo");
        assert_eq!(truncate("héllo", 4), "hél…");
        assert_eq!(truncate("héllo", 1), "…");
        assert_eq!(truncate("", 0), "");
    }
}
