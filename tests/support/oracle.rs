//! Checks on tokens and matches that hold for any input, shared by `tests/fuzz.rs` and the AFL harness in
//! `fuzz/fuzz_targets/tokenize.rs`, so both fail on the same defects.

use language_tokenizer::{Algorithm, MatchMode, MatchResult, Token, find_all_matches, find_match, tokenize};
use unicode_normalization::UnicodeNormalization;

/// Whether `c` is one of the characters that the tokenizers read as an apostrophe.
const fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '\u{2018}'..='\u{201B}' | '\u{2BC}' | '\u{5F3}')
}

/// Lowercases `text` like the tokenizers do, as far as `check_tokens` needs to compare a case-sensitive token with
/// the lowercase one.
fn fold(text: &str, algorithm: Algorithm) -> String {
    let mut folded = String::with_capacity(text.len());

    for c in text.chars() {
        match c {
            'İ' => folded.push('i'),
            'I' if algorithm == Algorithm::Turkish => folded.push('ı'),
            // A final sigma is the same letter, and the Armenian ligature is two.
            'ς' => folded.push('σ'),
            _ => folded.extend(c.to_lowercase()),
        }
    }

    folded.replace("եւ", "եվ")
}

/// The tokens as `(text, start, len)`, since `Token` equality compares only texts.
fn spans(tokens: &[Token]) -> Vec<(&str, u32, u32)> {
    tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect()
}

/// Panics unless `tokens` is a valid tokenization of `text`:
/// - spans inside the text and ascending, with no space at either end;
/// - words without spaces but with a letter or number;
/// - the same result on a second call;
/// - a source slice that is a word on its own;
/// - the same spans, and the same words in lowercase, with the other `case_sensitive`;
/// - the same words from the canonically equal text in NFD.
pub fn check_tokens(text: &str, algorithm: Algorithm, case_sensitive: bool, tokens: &[Token]) {
    let chars: Vec<char> = text.chars().collect();
    let mut previous_start = 0;

    for token in tokens {
        assert!(
            !token.text.is_empty() && token.len > 0,
            "{algorithm} empty token {token:?} on {text:?}"
        );
        assert!(
            !token.text.contains(char::is_whitespace) && token.text.contains(char::is_alphanumeric),
            "{algorithm} token {token:?} is not a word, on {text:?}"
        );
        assert!(
            token.start >= previous_start,
            "{algorithm} token starts go backwards at {token:?} on {text:?}"
        );
        assert!(
            token.start as usize + token.len as usize <= chars.len(),
            "{algorithm} {token:?} is outside {} chars of {text:?}",
            chars.len()
        );
        previous_start = token.start;

        let slice = &chars[token.start as usize..(token.start + token.len) as usize];
        assert!(
            !slice[0].is_whitespace() && !slice[slice.len() - 1].is_whitespace(),
            "{algorithm} {token:?} of {text:?} has a space at its end: {slice:?}"
        );

        // Elision and Esperanto quotes depend on the context, so the slice may give other words, but never none.
        // Width forms and compatibility Hangul fold in context only: a lone half-width mark is no word after NFKC.
        if slice
            .iter()
            .any(|c| matches!(c, '\u{3130}'..='\u{318F}' | '\u{FF00}'..='\u{FFEF}'))
        {
            continue;
        }
        let slice: String = slice.iter().collect();
        assert!(
            !tokenize(&slice, algorithm, case_sensitive).unwrap().is_empty(),
            "{algorithm} {token:?} of {text:?} is no word on its own: {slice:?}"
        );
    }

    assert_eq!(
        spans(&tokenize(text, algorithm, case_sensitive).unwrap()),
        spans(tokens),
        "{algorithm} non-deterministic on {text:?}"
    );

    let other = tokenize(text, algorithm, !case_sensitive).unwrap();
    assert_eq!(
        other.iter().map(|t| (t.start, t.len)).collect::<Vec<_>>(),
        tokens.iter().map(|t| (t.start, t.len)).collect::<Vec<_>>(),
        "{algorithm} case_sensitive={case_sensitive} moves the tokens of {text:?}"
    );
    for (token, other) in tokens.iter().zip(&other) {
        assert_eq!(
            fold(&token.text, algorithm),
            fold(&other.text, algorithm),
            "{algorithm} case_sensitive={case_sensitive} changes more than the case of {token:?} on {text:?}"
        );
    }

    let decomposed: String = text.nfd().collect();
    assert_eq!(
        tokenize(&decomposed, algorithm, case_sensitive)
            .unwrap()
            .iter()
            .map(|t| &t.text)
            .collect::<Vec<_>>(),
        tokens.iter().map(|t| &t.text).collect::<Vec<_>>(),
        "{algorithm} NFD of {text:?} gives other words"
    );
}

/// Panics unless the tokens of ordinary text, whose slice has no apostrophe in or next to it, give exactly themselves
/// when their source slice is tokenized alone. Group overlapping spans because one character can expand into several
/// words, as in `℅30` where both `c` and `o30` include `℅`. Stricter than `check_tokens`, which holds for any
/// input: elisions and the like make other text give other words.
// The AFL harness has no real text.
#[allow(dead_code)]
pub fn check_slices(text: &str, algorithm: Algorithm, case_sensitive: bool, tokens: &[Token]) {
    let chars: Vec<char> = text.chars().collect();

    for group in tokens.chunk_by(|a, b| b.start < a.start + a.len) {
        let last = &group[group.len() - 1];
        let (start, end) = (group[0].start as usize, (last.start + last.len) as usize);
        let slice = &chars[start..end];
        let before = start.checked_sub(1).map(|at| chars[at]);
        if slice.iter().copied().any(is_apostrophe)
            || before.is_some_and(is_apostrophe)
            || chars.get(end).copied().is_some_and(is_apostrophe)
        {
            continue;
        }

        let slice: String = slice.iter().collect();
        assert_eq!(
            tokenize(&slice, algorithm, case_sensitive)
                .unwrap()
                .iter()
                .map(|token| token.text.as_str())
                .collect::<Vec<_>>(),
            group.iter().map(|token| token.text.as_str()).collect::<Vec<_>>(),
            "{algorithm} {group:?} of {text:?} is not itself on its own: {slice:?}"
        );
    }
}

/// The edit distance between `a` and `b`, written the plain way, as a reference for the matcher's.
fn edit_distance(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();

    for (i, &ca) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diagonal + usize::from(ca != cb)).min(above + 1).min(row[j] + 1);
            diagonal = above;
        }
    }

    row[b.len()]
}

/// The similarity of two token texts that the matcher gives, if it is at least `floor`.
#[allow(clippy::cast_precision_loss)]
fn similarity(a: &str, b: &str, floor: f64) -> Option<f64> {
    if a == b {
        return Some(1.0);
    }

    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let longest = a.len().max(b.len());
    if longest > 256 {
        return None;
    }

    let score = 1.0 - edit_distance(&a, &b) as f64 / longest as f64;
    (score >= floor).then_some(score)
}

/// Every match of `needle` in `haystack`, as the matcher is documented to find them, without case folding.
#[allow(clippy::cast_precision_loss)]
fn expected_matches(haystack: &[Token], needle: &[Token], mode: MatchMode) -> Vec<MatchResult> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }

    let threshold = match mode {
        MatchMode::Exact => None,
        MatchMode::Fuzzy { threshold } | MatchMode::Both { threshold } => {
            (0.0..=1.0).contains(&threshold).then_some(threshold)
        }
    };

    haystack
        .windows(needle.len())
        .filter_map(|window| {
            let first = &window[0];
            let last = &window[window.len() - 1];
            let (offset, len) = (
                first.start,
                last.start.saturating_add(last.len).saturating_sub(first.start),
            );

            let exact = window.iter().zip(needle).all(|(a, b)| a.text == b.text);
            if exact && !matches!(mode, MatchMode::Fuzzy { .. }) {
                return Some(MatchResult::Exact { offset, len });
            }

            let threshold = threshold.filter(|_| !matches!(mode, MatchMode::Exact))?;
            let floor = threshold.min(0.5);
            let total = window
                .iter()
                .zip(needle)
                .map(|(a, b)| similarity(&a.text, &b.text, floor))
                .sum::<Option<f64>>()?;
            let score = total / window.len() as f64;

            (score >= threshold).then_some(MatchResult::Fuzzy { offset, len, score })
        })
        .collect()
}

/// Whether two results are the same match, with scores compared to rounding.
fn same_match(a: &MatchResult, b: &MatchResult) -> bool {
    match (a, b) {
        (MatchResult::Exact { offset: o1, len: l1 }, MatchResult::Exact { offset: o2, len: l2 }) => {
            (o1, l1) == (o2, l2)
        }
        (
            MatchResult::Fuzzy {
                offset: o1,
                len: l1,
                score: s1,
            },
            MatchResult::Fuzzy {
                offset: o2,
                len: l2,
                score: s2,
            },
        ) => (o1, l1) == (o2, l2) && (s1 - s2).abs() < 1e-9,
        _ => false,
    }
}

/// Panics unless the matches of `needle` in `haystack`, from a text of `chars` characters, make sense: inside the text,
/// scored in `[0, 1]`, the first one first, every exact match found by the fuzzy modes too, and, without `permissive`,
/// exactly the matches that an edit distance written out here gives, with the same scores.
pub fn check_matching(
    chars: usize,
    haystack: &[Token],
    needle: &[Token],
    algorithm: Algorithm,
    mode: MatchMode,
    permissive: bool,
) {
    let first = find_match(haystack, needle, algorithm, mode, permissive);
    let all = find_all_matches(haystack, needle, algorithm, mode, permissive);
    // `Both` prefers a later exact match over an earlier fuzzy one, so only the pure modes must agree.
    if !matches!(mode, MatchMode::Both { .. }) {
        assert_eq!(first, all.first().copied(), "{algorithm} {mode:?}");
    }

    let span = |found: &MatchResult| match *found {
        MatchResult::Exact { offset, len } => (offset, len),
        MatchResult::Fuzzy { offset, len, score } => {
            assert!((0.0..=1.0).contains(&score), "{algorithm} score {score}");
            (offset, len)
        }
    };
    let spans: Vec<_> = all.iter().map(span).collect();
    for found in first.iter().chain(&all) {
        let (offset, len) = span(found);
        assert!(
            offset as usize + len as usize <= chars,
            "{algorithm} match ({offset}, {len}) of {chars} chars"
        );
    }

    if let MatchMode::Fuzzy { threshold } | MatchMode::Both { threshold } = mode
        && (0.0..=1.0).contains(&threshold)
    {
        for exact in find_all_matches(haystack, needle, algorithm, MatchMode::Exact, permissive) {
            assert!(
                spans.contains(&span(&exact)),
                "{algorithm} {mode:?} misses the exact match {exact:?}"
            );
        }
    }

    if permissive {
        // Equal texts stay equal when they are lowercased, so permissive matching finds what the strict one does.
        if matches!(mode, MatchMode::Exact) {
            for exact in find_all_matches(haystack, needle, algorithm, mode, false) {
                assert!(spans.contains(&span(&exact)), "{algorithm} permissive misses {exact:?}");
            }
        }
        return;
    }

    let expected = expected_matches(haystack, needle, mode);
    assert!(
        all.len() == expected.len() && all.iter().zip(&expected).all(|(a, b)| same_match(a, b)),
        "{algorithm} {mode:?} finds {all:?}, an edit distance gives {expected:?}"
    );

    // The first match is the first one that is exact, in `Both`, which tries every position exactly first.
    let expected_first = if matches!(mode, MatchMode::Both { .. }) {
        expected
            .iter()
            .find(|found| matches!(found, MatchResult::Exact { .. }))
            .or_else(|| expected.first())
    } else {
        expected.first()
    };
    assert!(
        first.as_ref().zip(expected_first).is_none_or(|(a, b)| same_match(a, b))
            && first.is_some() == expected_first.is_some(),
        "{algorithm} {mode:?} first match is {first:?}, an edit distance gives {expected_first:?}"
    );
}
