//! Text helpers.

/// Lower-cases `s` and joins its alphanumeric words with `-`.
///
/// `"Hello, World!"` becomes `"hello-world"`.
pub fn slugify(s: &str) -> String {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join("-")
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
