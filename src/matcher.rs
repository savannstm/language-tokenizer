//! Search one token sequence for another. [`find_match`](crate::find_match) returns the first hit and
//! [`find_all_matches`](crate::find_all_matches) every one, exactly or by similarity. Offsets and lengths
//! count characters of the original text.
//!
//! ```
//! # #[cfg(any(feature = "snowball", feature = "system-snowball"))]
//! # {
//! use language_tokenizer::{Algorithm, MatchMode, find_all_matches, tokenize};
//!
//! let text = tokenize("a cat and two cats", Algorithm::English, false).unwrap();
//! let query = tokenize("cat", Algorithm::English, false).unwrap();
//! let hits = find_all_matches(&text, &query, Algorithm::English, MatchMode::Exact, false);
//! assert_eq!(hits.len(), 2);
//! # }
//! ```

use std::cell::{Cell, OnceCell};
use std::ops::Range;

use crate::types::{Algorithm, MatchMode, MatchResult, Token};

pub fn lowercase_chars(s: &str) -> impl Iterator<Item = char> + '_ {
    // Unicode lowercases `İ` to `i` and a combining dot, which then matches no other spelling of the word.
    s.chars().flat_map(|c| if c == 'İ' { 'i' } else { c }.to_lowercase())
}

fn push_lowercase(s: &str, out: &mut String) {
    if s.is_ascii() {
        let start = out.len();
        out.push_str(s);
        out[start..].make_ascii_lowercase();
    } else {
        out.extend(lowercase_chars(s));
    }
}

/// Lowercases `word` into `out` by the language rules of `algorithm`.
pub fn lowercase_into(word: &str, algorithm: Algorithm, out: &mut String) {
    out.clear();
    out.reserve(word.len());
    match algorithm {
        // Turkish lowercases `I` to dotless `ı`, and `İ` to `i`.
        Algorithm::Turkish => {
            for c in word.chars() {
                match c {
                    'I' => out.push('ı'),
                    'İ' => out.push('i'),
                    _ => out.extend(c.to_lowercase()),
                }
            }
        }
        // Irish hyphenates a lowercase `h`, `n` or `t` mutation before a capital vowel: `nAthair` is `n-athair`.
        Algorithm::Irish => match word.as_bytes().first() {
            Some(&(b'h' | b'n' | b't'))
                if word[1..].starts_with(['A', 'E', 'I', 'O', 'U', 'Á', 'É', 'Í', 'Ó', 'Ú']) =>
            {
                out.push_str(&word[..1]);
                out.push('-');
                push_lowercase(&word[1..], out);
            }
            _ => push_lowercase(word, out),
        },
        // A final sigma is the same letter, and the stemmer writes it as `σ`.
        Algorithm::Greek => {
            for c in lowercase_chars(word) {
                out.push(if c == 'ς' { 'σ' } else { c });
            }
        }
        // The `և` ligature normalizes to `եւ`, but capitalizes as `Եվ`.
        Algorithm::Armenian => {
            let mut chars = lowercase_chars(word).peekable();
            while let Some(c) = chars.next() {
                if c == 'և' || (c == 'ե' && chars.next_if_eq(&'ւ').is_some()) {
                    out.push_str("եվ");
                } else {
                    out.push(c);
                }
            }
        }
        _ => push_lowercase(word, out),
    }
}

/// Lowercases `word` by the language rules of `algorithm`.
#[must_use]
pub fn lowercase(word: &str, algorithm: Algorithm) -> String {
    let mut out = String::new();
    lowercase_into(word, algorithm, &mut out);
    out
}

/// Whether `haystack` has a capital wherever `needle` has one. Texts of different lengths can't be aligned, so only
/// their numbers of capitals are compared.
fn capitals_cover(haystack: &str, needle: &str) -> bool {
    if haystack.chars().count() == needle.chars().count() {
        haystack
            .chars()
            .zip(needle.chars())
            .all(|(a, b)| a.is_uppercase() || !b.is_uppercase())
    } else {
        let count = |text: &str| text.chars().filter(|c| c.is_uppercase()).count();
        let first_upper = |text: &str| text.chars().next().is_some_and(char::is_uppercase);
        count(haystack) >= count(needle) && (!first_upper(needle) || first_upper(haystack))
    }
}

/// In fuzzy matching, every token must score at least this much (or the threshold, if lower), so that a long phrase
/// can't average away a wholly different word.
const MIN_TOKEN_SCORE: f64 = 0.5;

/// Longer tokens only match if equal, since the time to compare them grows with the square of their length.
const MAX_FUZZY_CHARS: usize = 256;

/// One search of `needle` in `haystack`. `needle` is non-empty and not longer than `haystack`.
struct Matcher<'a> {
    haystack: &'a [Token],
    needle: &'a [Token],
    algorithm: Algorithm,
    /// Haystack texts, lowercased on first use, and lowercased needle texts. Only for permissive matching.
    lowercased: Option<(Vec<OnceCell<String>>, Vec<String>)>,
    /// Reusable DP row buffer for Levenshtein similarity.
    lev_row: Cell<Vec<usize>>,
    /// Reusable buffer for the shorter token's chars, so the DP loop doesn't decode UTF-8 per row.
    lev_chars: Cell<Vec<char>>,
}

impl<'a> Matcher<'a> {
    fn new(haystack: &'a [Token], needle: &'a [Token], algorithm: Algorithm, permissive: bool) -> Option<Self> {
        if needle.is_empty() || needle.len() > haystack.len() {
            return None;
        }

        Some(Self {
            haystack,
            needle,
            algorithm,
            lowercased: permissive.then(|| {
                (
                    haystack.iter().map(|_| OnceCell::new()).collect(),
                    needle.iter().map(|token| lowercase(&token.text, algorithm)).collect(),
                )
            }),
            lev_row: Cell::new(Vec::new()),
            lev_chars: Cell::new(Vec::new()),
        })
    }

    /// Token indices of the haystack where a match can start.
    const fn positions(&self) -> Range<usize> {
        0..self.haystack.len() - self.needle.len() + 1
    }

    /// Texts to compare for the needle token at `index`, with the match starting at `position`.
    fn texts(&self, position: usize, index: usize) -> (&str, &str) {
        match &self.lowercased {
            Some((haystack, needle)) => (
                haystack[position + index]
                    .get_or_init(|| lowercase(&self.haystack[position + index].text, self.algorithm)),
                &needle[index],
            ),
            None => (&self.haystack[position + index].text, &self.needle[index].text),
        }
    }

    /// Permissive matching requires each haystack token to be capitalized wherever the needle token is.
    fn capitals_allow(&self, window: &[Token]) -> bool {
        self.lowercased.is_none()
            || window
                .iter()
                .zip(self.needle)
                .all(|(a, b)| capitals_cover(&a.text, &b.text))
    }

    /// Char offset and char length of `window` in the original text.
    const fn span(window: &[Token]) -> (u32, u32) {
        let offset = window[0].start;
        let last = &window[window.len() - 1];

        // Saturates for hand-built token lists whose starts don't ascend or overflow `u32`.
        (offset, last.start.saturating_add(last.len).saturating_sub(offset))
    }

    fn exact(&self, position: usize) -> Option<MatchResult> {
        let window = &self.haystack[position..position + self.needle.len()];
        let equal = (0..window.len()).all(|index| {
            let (a, b) = self.texts(position, index);
            a == b
        });

        (equal && self.capitals_allow(window)).then(|| {
            let (offset, len) = Self::span(window);
            MatchResult::Exact { offset, len }
        })
    }

    #[allow(clippy::cast_precision_loss)]
    fn token_similarity(&self, a: &str, b: &str, floor: f64) -> Option<f64> {
        if a == b {
            return Some(1.0);
        }

        let (len_a, len_b) = (a.chars().count(), b.chars().count());
        let (short, long, short_len, long_len) = if len_a <= len_b {
            (a, b, len_a, len_b)
        } else {
            (b, a, len_b, len_a)
        };

        if long_len > MAX_FUZZY_CHARS {
            return None;
        }

        // Levenshtein distance is at least `long_len - short_len`; bail out before DP when even that fails `floor`.
        let max_similarity = 1.0 - ((long_len - short_len) as f64) / (long_len as f64);
        if max_similarity < floor {
            return None;
        }
        if short_len == 0 {
            return Some(0.0);
        }

        let mut row = self.lev_row.take();
        row.clear();
        row.extend(0..=short_len);
        let mut chars = self.lev_chars.take();
        chars.clear();
        chars.extend(short.chars());

        for (i, cl) in long.chars().enumerate() {
            let mut prev = i;
            row[0] = i + 1;
            for (j, &cs) in chars.iter().enumerate() {
                let cur = row[j + 1];
                row[j + 1] = if cl == cs { prev } else { prev.min(cur).min(row[j]) + 1 };
                prev = cur;
            }
        }

        let dist = row[short_len];
        self.lev_row.set(row);
        self.lev_chars.set(chars);

        let similarity = 1.0 - (dist as f64) / (long_len as f64);
        (similarity >= floor).then_some(similarity)
    }

    #[allow(clippy::cast_precision_loss)]
    fn fuzzy(&self, position: usize, threshold: f64) -> Option<MatchResult> {
        // Nothing can match outside of the range, and `NaN` fails the check too.
        if !(0.0..=1.0).contains(&threshold) {
            return None;
        }

        let window = &self.haystack[position..position + self.needle.len()];
        if !self.capitals_allow(window) {
            return None;
        }

        let floor = threshold.min(MIN_TOKEN_SCORE);
        let score = (0..window.len())
            .map(|index| {
                let (a, b) = self.texts(position, index);
                self.token_similarity(a, b, floor)
            })
            .sum::<Option<f64>>()?
            / window.len() as f64;

        (score >= threshold).then(|| {
            let (offset, len) = Self::span(window);
            MatchResult::Fuzzy { offset, len, score }
        })
    }

    fn at(&self, position: usize, mode: MatchMode) -> Option<MatchResult> {
        match mode {
            MatchMode::Exact => self.exact(position),
            MatchMode::Fuzzy { threshold } => self.fuzzy(position, threshold),
            MatchMode::Both { threshold } => self.exact(position).or_else(|| self.fuzzy(position, threshold)),
        }
    }
}

/// Matches two [`Vec`]s of tokens based on [`MatchMode`] and returns the first match.
///
/// # Parameters
///
/// - `haystack` - haystack to seek.
/// - `needle` - needle to match.
/// - `algorithm` - algorithm of the tokens. Permissive matching lowercases them by its language rules.
/// - `mode` - [`MatchMode`] to use for matching. See the enum for more info.
/// - `permissive` - Ignores case, as long as `haystack` is capitalized wherever `needle` is.
///
/// # Returns
///
/// - [`MatchResult`] if match is found.
/// - [`None`] otherwise.
///
/// # Example
///
/// ```
/// # #[cfg(any(feature = "snowball", feature = "system-snowball"))]
/// # {
/// use language_tokenizer::{MatchMode, Algorithm, find_match, tokenize};
///
/// let haystack = "that's someone who can rizz just like a skibidi! zoomer slang rocks, 67";
/// let needle = "like a skibidi";
///
/// let haystack = tokenize(haystack, Algorithm::English, false).unwrap();
/// let needle = tokenize(needle, Algorithm::English, false).unwrap();
///
/// assert!(find_match(&haystack, &needle, Algorithm::English, MatchMode::Exact, false).is_some());
/// # }
/// ```
///
#[must_use]
pub fn find_match(
    haystack: &[Token],
    needle: &[Token],
    algorithm: Algorithm,
    mode: MatchMode,
    permissive: bool,
) -> Option<MatchResult> {
    let matcher = Matcher::new(haystack, needle, algorithm, permissive)?;
    let mut positions = matcher.positions();

    match mode {
        // Here an exact match anywhere wins over an earlier fuzzy one.
        MatchMode::Both { threshold } => positions.find_map(|position| matcher.exact(position)).or_else(|| {
            matcher
                .positions()
                .find_map(|position| matcher.fuzzy(position, threshold))
        }),
        _ => positions.find_map(|position| matcher.at(position, mode)),
    }
}

/// Matches two [`Vec`]s of tokens based on [`MatchMode`] and returns all matches, in haystack order.
/// With [`MatchMode::Both`], each position is matched exactly, and if that fails, fuzzily.
///
/// # Parameters
///
/// - `haystack` - haystack to seek.
/// - `needle` - needle to match.
/// - `algorithm` - algorithm of the tokens. Permissive matching lowercases them by its language rules.
/// - `mode` - [`MatchMode`] to use for matching. See the enum for more info.
/// - `permissive` - Ignores case, as long as `haystack` is capitalized wherever `needle` is.
///
/// # Returns
///
/// - [`Vec`] of [`MatchResult`]s. If no matches were found, it is empty.
///
/// # Example
///
/// ```
/// # #[cfg(any(feature = "snowball", feature = "system-snowball"))]
/// # {
/// use language_tokenizer::{MatchMode, Algorithm, find_all_matches, tokenize};
///
/// let haystack = "that's someone who can rizz just like a skibidi! zoomer slang rocks, 67";
/// let needle = "like a skibidi";
///
/// let haystack = tokenize(haystack, Algorithm::English, false).unwrap();
/// let needle = tokenize(needle, Algorithm::English, false).unwrap();
///
/// let matches = find_all_matches(&haystack, &needle, Algorithm::English, MatchMode::Exact, false);
/// assert_eq!(matches.len(), 1);
/// # }
/// ```
///
#[must_use]
pub fn find_all_matches(
    haystack: &[Token],
    needle: &[Token],
    algorithm: Algorithm,
    mode: MatchMode,
    permissive: bool,
) -> Vec<MatchResult> {
    Matcher::new(haystack, needle, algorithm, permissive).map_or_else(Vec::new, |matcher| {
        matcher
            .positions()
            .filter_map(|position| matcher.at(position, mode))
            .collect()
    })
}

#[cfg(test)]
mod tests;
