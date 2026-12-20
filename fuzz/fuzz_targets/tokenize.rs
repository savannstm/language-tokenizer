//! Tokenizes two texts with any algorithm, checks the token spans, and matches one against the other.
//! Input: algorithm byte, options byte, threshold byte, then `haystack [NUL needle]`.

use language_tokenizer::{Algorithm, MatchMode, MatchResult, Token, find_match, tokenize};

#[path = "../../tests/support/oracle.rs"]
mod oracle;

pub fn main() {
    // The fork server starts inside `fuzz!`, so the embedded dictionaries load once here, not in every child.
    #[cfg(feature = "lindera")]
    for algorithm in [Algorithm::Japanese, Algorithm::Chinese, Algorithm::Korean] {
        tokenize("東京 中文 한국", algorithm, false).expect("embedded dictionary");
    }
    afl::fuzz!(|data: &[u8]| run(data));
}

fn run(data: &[u8]) {
    let [selector, options, threshold, input @ ..] = data else {
        return;
    };
    // -1 (`None`) through the last algorithm.
    let count = Algorithm::LAST_DISCRIMINANT as u8 + 2;
    let algorithm = Algorithm::try_from((selector % count) as i8 - 1).expect("in range");
    let case_sensitive = options & 1 != 0;
    let permissive = options & 2 != 0;
    // Goes slightly past 1.0, where nothing may match.
    let threshold = f64::from(*threshold) / 200.0;

    let text = String::from_utf8_lossy(input);
    let (haystack_text, needle_text) = text.split_once('\0').unwrap_or((&text, &text));
    let Some(haystack) = checked_tokenize(haystack_text, algorithm, case_sensitive) else {
        return;
    };
    let Some(needle) = checked_tokenize(needle_text, algorithm, case_sensitive) else {
        return;
    };

    // Fuzzy matching is quadratic, so long inputs would only report timeouts.
    let small = |tokens: &[Token]| tokens.len() <= 32 && tokens.iter().all(|token| token.text.chars().count() <= 128);
    let mode = match (options >> 2) % 3 {
        1 if small(&haystack) && small(&needle) => MatchMode::Fuzzy { threshold },
        2 if small(&haystack) && small(&needle) => MatchMode::Both { threshold },
        _ => MatchMode::Exact,
    };

    oracle::check_matching(
        haystack_text.chars().count(),
        &haystack,
        &needle,
        algorithm,
        mode,
        permissive,
    );

    // A window of the haystack, used as the needle, matches no later than where it is, unless a fuzzy threshold over
    // 1.0 rules out every match.
    if !haystack.is_empty() && (threshold <= 1.0 || matches!(mode, MatchMode::Exact)) {
        let start = usize::from(options >> 4) % haystack.len();
        let len = 1 + usize::from(selector / count) % (haystack.len() - start).min(8);
        let found = find_match(&haystack, &haystack[start..start + len], algorithm, mode, permissive);
        let offset = match found.expect("a window of the haystack matches") {
            MatchResult::Exact { offset, .. } | MatchResult::Fuzzy { offset, .. } => offset,
        };
        assert!(
            offset <= haystack[start].start,
            "window at {} matched at {offset}",
            haystack[start].start
        );
    }
}

fn checked_tokenize(text: &str, algorithm: Algorithm, case_sensitive: bool) -> Option<Vec<Token>> {
    let tokens = tokenize(text, algorithm, case_sensitive).ok()?;
    oracle::check_tokens(text, algorithm, case_sensitive, &tokens);
    Some(tokens)
}
