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

/// Greedily wraps the whitespace-separated words of `s` into lines of at most
/// `width` characters, joined with single spaces. A word longer than `width`
/// gets a line of its own.
pub fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut line_len = 0;
    for word in s.split_whitespace() {
        let word_len = word.chars().count();
        if line_len > 0 && line_len + 1 + word_len > width {
            lines.push(std::mem::take(&mut line));
            line_len = 0;
        }
        if line_len > 0 {
            line.push(' ');
            line_len += 1;
        }
        line.push_str(word);
        line_len += word_len;
    }
    if line_len > 0 {
        lines.push(line);
    }
    lines
}

/// Upper-cases the first letter of each whitespace-separated word and
/// lower-cases the rest, keeping whitespace as is. The small words `a`, `an`,
/// `the`, `of`, `and`, `in` and `on` stay lower-case unless they come first.
///
/// `"the lord OF the rings"` becomes `"The Lord of the Rings"`.
pub fn title_case(s: &str) -> String {
    const SMALL: [&str; 7] = ["a", "an", "the", "of", "and", "in", "on"];
    let mut out = String::with_capacity(s.len());
    let mut first = true;
    for piece in s.split_inclusive(char::is_whitespace) {
        let word = piece.trim_end_matches(char::is_whitespace);
        let lower = word.to_lowercase();
        if word.is_empty() || (!first && SMALL.contains(&lower.as_str())) {
            out.push_str(&lower);
        } else {
            let mut chars = lower.chars();
            if let Some(c) = chars.next() {
                out.extend(c.to_uppercase());
                out.push_str(chars.as_str());
            }
            first = false;
        }
        out.push_str(&piece[word.len()..]);
    }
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

    #[test]
    fn wrap_greedy_by_chars() {
        assert_eq!(wrap("the quick brown fox", 10), ["the quick", "brown fox"]);
        assert_eq!(wrap("  a \t b\n c ", 3), ["a b", "c"]);
        assert_eq!(wrap("héllo wörld", 5), ["héllo", "wörld"]);
        assert_eq!(wrap("a verylongword b", 4), ["a", "verylongword", "b"]);
        assert!(wrap("", 5).is_empty());
        assert!(wrap("   ", 5).is_empty());
    }

    #[test]
    fn title_case_keeps_small_words_lower() {
        assert_eq!(title_case("the lord OF the rings"), "The Lord of the Rings");
        assert_eq!(title_case("AN apple a day"), "An Apple a Day");
        assert_eq!(title_case("  war  and\tpeace "), "  War  and\tPeace ");
        assert_eq!(title_case("éCOLE ON île"), "École on Île");
        assert_eq!(title_case(""), "");
    }
}
