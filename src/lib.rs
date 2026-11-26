#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![doc = include_str!("../README.md")]

#[cfg(feature = "icu")]
use icu_segmenter::{WordSegmenter, WordSegmenterBorrowed, options::WordBreakInvariantOptions};
#[cfg(feature = "lindera")]
use lindera::{
    analysis::tokenizer::Tokenizer,
    dictionary::{load_dictionary, load_fs_dictionary},
    mode::Mode,
    segmenter::Segmenter,
};
use num_enum::{IntoPrimitive, TryFromPrimitive};
#[cfg(feature = "serde")]
use serde::{
    de::{self, SeqAccess, Visitor},
    ser::SerializeTuple,
    {Deserialize, Deserializer, Serialize, Serializer},
};
#[cfg(feature = "serde")]
use std::fmt;
#[cfg(feature = "snowball")]
use std::mem::transmute;
use std::ops::Range;
#[cfg(feature = "lindera")]
use std::{
    path::PathBuf,
    sync::{Mutex, OnceLock, PoisonError},
};
use strum_macros::Display;
use thiserror::Error;
#[cfg(feature = "snowball")]
use unicode_normalization::UnicodeNormalization;
#[cfg(feature = "snowball")]
use unicode_segmentation::UnicodeSegmentation;
#[cfg(feature = "snowball")]
use waken_snowball::{Algorithm as SnowballAlgorithm, stem};

/// Defines a CJK Lindera tokenizer: a lazily-built [`Tokenizer`] shared by all threads, which loads
/// its dictionary from the path set via [`set_dictionary_path`], falling back to `$embedded_uri`
/// (an `embedded://...` Lindera URI) if no path was set.
#[cfg(feature = "lindera")]
macro_rules! lindera_language {
    ($module:ident, $algorithm:expr, $embedded_uri:expr) => {
        mod $module {
            use super::{
                Algorithm, Error, Mode, Mutex, OnceLock, PathBuf, PoisonError, Segmenter, Tokenizer, load_dictionary,
                load_fs_dictionary,
            };

            pub(crate) static DICTIONARY_PATH: OnceLock<PathBuf> = OnceLock::new();
            static TOKENIZER: OnceLock<Tokenizer> = OnceLock::new();
            /// Held while loading or configuring: the dictionary loads once, and settings can't change meanwhile.
            static LOCK: Mutex<()> = Mutex::new(());

            /// Runs `set` only if the tokenizer isn't built yet, returns `false` otherwise.
            pub(crate) fn configure(set: impl FnOnce() -> bool) -> bool {
                let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
                TOKENIZER.get().is_none() && set()
            }

            /// Returns this language's tokenizer, building it on first use.
            pub(crate) fn tokenizer() -> Result<&'static Tokenizer, Error> {
                if let Some(tokenizer) = TOKENIZER.get() {
                    return Ok(tokenizer);
                }

                let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);

                if let Some(tokenizer) = TOKENIZER.get() {
                    return Ok(tokenizer);
                }

                let dictionary = DICTIONARY_PATH
                    .get()
                    .map_or_else(|| load_dictionary($embedded_uri), |path| load_fs_dictionary(path))
                    .map_err(|error| Error::NoDictionary($algorithm, error.to_string()))?;

                Ok(TOKENIZER.get_or_init(|| Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None))))
            }
        }
    };
}

/// Which embedded Japanese dictionary to fall back to when no path is set via
/// [`set_dictionary_path`]. Multiple `japanese-lindera-embed-*` features may be enabled at
/// once - which one is actually *used* is a runtime choice, made via
/// [`set_japanese_embedded_dictionary`].
#[cfg(feature = "japanese-lindera")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JapaneseDictionaryKind {
    Ipadic,
    IpadicNeologd,
    Unidic,
}

#[cfg(feature = "japanese-lindera")]
static JAPANESE_EMBEDDED_KIND: OnceLock<JapaneseDictionaryKind> = OnceLock::new();

/// Selects which embedded Japanese dictionary [`tokenize`] falls back to when no path is
/// set via [`set_dictionary_path`]. Selecting a `kind` whose `japanese-lindera-embed-*` feature
/// wasn't compiled in makes that fallback fail with [`Error::NoDictionary`].
///
/// Only the first call counts, and only before the Japanese tokenizer is built. Returns `true`
/// if `kind` was applied.
#[cfg(feature = "japanese-lindera")]
pub fn set_japanese_embedded_dictionary(kind: JapaneseDictionaryKind) -> bool {
    japanese::configure(|| JAPANESE_EMBEDDED_KIND.set(kind).is_ok())
}

/// Resolves the embedded Japanese dictionary URI to fall back to: whichever kind
/// [`set_japanese_embedded_dictionary`] selected, or - if none was chosen - the best
/// dictionary actually compiled in, preferring `ipadic-neologd` > `unidic` > `ipadic`.
#[cfg(feature = "japanese-lindera")]
fn japanese_embedded_uri() -> &'static str {
    let kind = JAPANESE_EMBEDDED_KIND.get().copied().unwrap_or_else(|| {
        if cfg!(feature = "japanese-lindera-embed-ipadic-neologd") {
            JapaneseDictionaryKind::IpadicNeologd
        } else if cfg!(feature = "japanese-lindera-embed-unidic") {
            JapaneseDictionaryKind::Unidic
        } else {
            JapaneseDictionaryKind::Ipadic
        }
    });

    match kind {
        JapaneseDictionaryKind::Ipadic => "embedded://ipadic",
        JapaneseDictionaryKind::IpadicNeologd => "embedded://ipadic-neologd",
        JapaneseDictionaryKind::Unidic => "embedded://unidic",
    }
}

#[cfg(feature = "japanese-lindera")]
lindera_language!(japanese, Algorithm::Japanese, crate::japanese_embedded_uri());
#[cfg(feature = "chinese-lindera")]
lindera_language!(chinese, Algorithm::Chinese, "embedded://cc-cedict");
#[cfg(feature = "korean-lindera")]
lindera_language!(korean, Algorithm::Korean, "embedded://ko-dic");

/// Sets the directory a CJK tokenizer loads its Lindera dictionary from at first use.
///
/// If `path` is `None` (or this is never called for `algorithm`), the tokenizer falls back
/// to its embedded dictionary, if the crate was built with a matching `*-embed-*` feature -
/// otherwise tokenizing that language returns [`Error::NoDictionary`].
///
/// Only the first path counts, and only before that language's tokenizer is built (by its first
/// successful [`tokenize`] call). Returns `true` if `path` was applied.
#[cfg(feature = "lindera")]
pub fn set_dictionary_path(algorithm: Algorithm, path: Option<PathBuf>) -> bool {
    let Some(path) = path else { return false };

    match algorithm {
        #[cfg(feature = "japanese-lindera")]
        Algorithm::Japanese => japanese::configure(|| japanese::DICTIONARY_PATH.set(path).is_ok()),
        #[cfg(feature = "chinese-lindera")]
        Algorithm::Chinese => chinese::configure(|| chinese::DICTIONARY_PATH.set(path).is_ok()),
        #[cfg(feature = "korean-lindera")]
        Algorithm::Korean => korean::configure(|| korean::DICTIONARY_PATH.set(path).is_ok()),
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, Display, Eq, IntoPrimitive, Ord, PartialEq, PartialOrd, TryFromPrimitive)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(into = "i8", try_from = "i8"))]
#[repr(i8)]
pub enum Algorithm {
    None = -1,

    Arabic,
    Armenian,
    Basque,
    Catalan,
    Danish,
    Dutch,
    DutchPorter,
    English,
    Esperanto,
    Estonian,
    Finnish,
    French,
    German,
    Greek,
    Hindi,
    Hungarian,
    Indonesian,
    Irish,
    Italian,
    Lithuanian,
    Lovins,
    Nepali,
    Norwegian,
    Porter,
    Portuguese,
    Romanian,
    Russian,
    Serbian,
    Spanish,
    Swedish,
    Tamil,
    Turkish,
    Yiddish,

    Japanese,
    Chinese,
    Korean,

    Thai,
    Burmese,
    Lao,
    Khmer,
}

impl Algorithm {
    pub const fn is_snowball(self) -> bool {
        !self.is_cjk() && !self.is_southeast_asian() && !matches!(self, Self::None)
    }

    pub const fn is_cjk(self) -> bool {
        matches!(self, Self::Japanese | Self::Chinese | Self::Korean)
    }

    pub const fn is_southeast_asian(self) -> bool {
        matches!(self, Self::Thai | Self::Burmese | Self::Lao | Self::Khmer)
    }
}

#[derive(Debug, Error)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub enum Error {
    #[error(
        "No tokenizer found for algorithm {0:?}, you might want to enable a crate feature that corresponds to desired \
         language."
    )]
    NoTokenizer(Algorithm),

    #[error(
        "No dictionary loaded for algorithm {0:?}: {1}. Set its dictionary path before tokenizing, or check that the \
         path points at a valid dictionary."
    )]
    NoDictionary(Algorithm, String),
}

/// Specifies mode for matching text in [`find_match`] and [`find_all_matches`] functions.
///
/// # Variants
///
/// - [`MatchMode::Exact`] - tokens are matched for exact similarity.
/// - [`MatchMode::Fuzzy`] - tokens are matched fuzzily. This variant holds fuzzy match threshold as [`f64`].
/// - [`MatchMode::Both`] - tokens are matches for exact similarity, and if match failed, tokens are matched fuzzily. This variant holds fuzzy match threshold as [`f64`].
///
/// # Note
///
/// Threshold should be in range of 0.0 and 1.0. Adjust threshold for your use case. Generally thresholds above 0.7-0.75 are fine, and generally you should use higher thresholds for smaller inputs.
///
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum MatchMode {
    Exact,
    Fuzzy { threshold: f64 },
    Both { threshold: f64 },
}

#[derive(Clone, Debug)]
pub struct Token {
    pub text: String,
    pub start: u32, // char offset in original input string
    pub len: u32,   // char length in original input string
}

impl<T> PartialEq<T> for Token
where
    T: AsRef<str>,
{
    fn eq(&self, other: &T) -> bool {
        self.text == other.as_ref()
    }
}

impl PartialEq for Token {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for Token {}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum MatchResult {
    /// Exact match result, containing match offset position in haystack, and match length in characters, from the start of the first matched token to the end of the last one.
    Exact { offset: u32, len: u32 },
    /// Fuzzy match result, containing match offset position in haystack, match length in characters, and match score as [`f64`].
    Fuzzy { offset: u32, len: u32, score: f64 },
}

#[cfg(feature = "serde")]
impl Serialize for MatchResult {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let (offset, len, score) = match *self {
            Self::Exact { offset, len } => (offset, len, None),
            Self::Fuzzy { offset, len, score } => (offset, len, Some(score)),
        };

        // Binary formats can't tell tuple lengths apart, so they get the score as an `Option`.
        if !serializer.is_human_readable() {
            return (offset, len, score).serialize(serializer);
        }

        match score {
            Some(score) => (offset, len, score).serialize(serializer),
            None => (offset, len).serialize(serializer),
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for MatchResult {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MatchResultVisitor;

        impl<'de> Visitor<'de> for MatchResultVisitor {
            type Value = MatchResult;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a tuple of length 2 or 3")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let offset: u32 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let len: u32 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;

                if let Some(score) = seq.next_element::<f64>()? {
                    Ok(MatchResult::Fuzzy { offset, len, score })
                } else {
                    Ok(MatchResult::Exact { offset, len })
                }
            }
        }

        if deserializer.is_human_readable() {
            return deserializer.deserialize_seq(MatchResultVisitor);
        }

        let (offset, len, score) = <(u32, u32, Option<f64>)>::deserialize(deserializer)?;

        Ok(score.map_or(Self::Exact { offset, len }, |score| Self::Fuzzy { offset, len, score }))
    }
}

#[cfg(feature = "serde")]
impl Serialize for MatchMode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tup = serializer.serialize_tuple(2)?;
        match *self {
            MatchMode::Exact => {
                tup.serialize_element(&0u8)?;
                tup.serialize_element(&0.0f64)?;
            }
            MatchMode::Fuzzy { threshold } => {
                tup.serialize_element(&1u8)?;
                tup.serialize_element(&threshold)?;
            }
            MatchMode::Both { threshold } => {
                tup.serialize_element(&2u8)?;
                tup.serialize_element(&threshold)?;
            }
        }
        tup.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for MatchMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MatchModeVisitor;

        impl<'de> Visitor<'de> for MatchModeVisitor {
            type Value = MatchMode;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a tuple [u8, f64]")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let tag: u8 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;

                let value: f64 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;

                match tag {
                    0 => Ok(MatchMode::Exact),
                    1 => Ok(MatchMode::Fuzzy { threshold: value }),
                    2 => Ok(MatchMode::Both { threshold: value }),
                    _ => Err(de::Error::custom(format!("invalid MatchMode tag: {}", tag))),
                }
            }
        }

        deserializer.deserialize_tuple(2, MatchModeVisitor)
    }
}

/// Converts ascending byte offsets in `text` to char offsets, counting each part of `text` only once.
#[cfg(any(feature = "snowball", feature = "lindera", feature = "icu"))]
fn char_offsets(text: &str) -> impl FnMut(usize) -> u32 {
    let (mut last_byte, mut chars) = (0, 0);

    move |byte| {
        chars += text[last_byte..byte].chars().count();
        last_byte = byte;
        chars as u32
    }
}

#[cfg(feature = "snowball")]
const fn normalize_punctuation(c: char) -> char {
    match c {
        '\u{2010}'..='\u{2015}' => '-',
        '\u{201C}'..='\u{201F}' => '"',
        '\u{2018}'..='\u{201B}' => '\'',
        _ => c,
    }
}

/// Lowercases `word` by the language rules of `algorithm`.
fn lowercase(word: &str, algorithm: Algorithm) -> String {
    match algorithm {
        // Turkish lowercases `I` to dotless `ı`, and `İ` to `i`.
        Algorithm::Turkish => word
            .chars()
            .map(|c| match c {
                'I' => 'ı',
                'İ' => 'i',
                _ => c,
            })
            .collect::<String>()
            .to_lowercase(),
        // Irish hyphenates a lowercase `n` or `t` mutation before a capital vowel: `nAthair` is `n-athair`.
        Algorithm::Irish => match word.as_bytes().first() {
            Some(&(b'n' | b't')) if word[1..].starts_with(['A', 'E', 'I', 'O', 'U', 'Á', 'É', 'Í', 'Ó', 'Ú']) => {
                format!("{}-{}", &word[..1], word[1..].to_lowercase())
            }
            _ => word.to_lowercase(),
        },
        _ => word.to_lowercase(),
    }
}

/// Copies the capitals of `original` onto `stemmed`, character by character.
#[cfg(feature = "snowball")]
fn restore_case(stemmed: &str, original: &str, algorithm: Algorithm) -> String {
    let mut original = original.chars();
    let mut restored = String::with_capacity(stemmed.len());

    for c in stemmed.chars() {
        // Irish stemming drops mutation letters (`mBád` is `bád`), so skip ahead to the matching letter.
        // A letter the stemmer substituted has no match, and takes the next one.
        let source = if algorithm == Algorithm::Irish {
            let mut ahead = original.clone();
            let found = ahead.find(|source| source.to_lowercase().eq([c]));

            if found.is_some() {
                original = ahead;
                found
            } else {
                original.next()
            }
        } else {
            original.next()
        };

        match source {
            Some('İ') if c == 'i' && algorithm == Algorithm::Turkish => restored.push('İ'),
            Some(source) if source.is_uppercase() => restored.extend(c.to_uppercase()),
            _ => restored.push(c),
        }
    }

    restored
}

#[cfg(feature = "snowball")]
fn tokenize_snowball(text: &str, algorithm: Algorithm, case_sensitive: bool) -> Vec<Token> {
    // SAFETY: Snowball variants of `Algorithm` are 0..=32 in `SnowballAlgorithm`'s order, and `tokenize` only passes those.
    let snowball_algorithm = unsafe { transmute::<Algorithm, SnowballAlgorithm>(algorithm) };
    let mut char_offset = char_offsets(text);
    let mut tokens = Vec::new();

    // Iterate over ORIGINAL text with byte indices
    for (byte_start, word) in text.unicode_word_indices() {
        let trimmed = word.trim_matches('\'');

        if !trimmed.chars().any(|c| c.is_alphabetic() || c.is_numeric()) {
            continue;
        }

        // Compute character offsets safely
        let start = char_offset(byte_start);
        let len = trimmed.chars().count();

        // Normalize + stem ONLY the token text. Stemmers expect lowercase input.
        let normalized: String = trimmed.nfkc().map(normalize_punctuation).collect();
        let lowercased = lowercase(&normalized, algorithm);
        let stemmed = stem(snowball_algorithm, &lowercased);

        let token_text = if case_sensitive {
            restore_case(&stemmed, &normalized, algorithm)
        } else {
            stemmed.into_owned()
        };

        tokens.push(Token {
            text: token_text,
            start,
            len: len as u32,
        });
    }

    tokens
}

/// A Lindera tokenize failure means the dictionary is unusable, reported as [`Error::NoDictionary`].
#[cfg(feature = "lindera")]
fn lindera_tokens(text: &str, tokenizer: &Tokenizer, algorithm: Algorithm) -> Result<Vec<Token>, Error> {
    tokenizer
        .tokenize(text)
        .map(|tokens| convert_lindera_tokens(text, tokens))
        .map_err(|error| Error::NoDictionary(algorithm, error.to_string()))
}

#[cfg(feature = "lindera")]
fn convert_lindera_tokens<'a>(text: &str, tokens: impl IntoIterator<Item = lindera::token::Token<'a>>) -> Vec<Token> {
    let mut char_offset = char_offsets(text);

    tokens
        .into_iter()
        .map(|tok| {
            let start = char_offset(tok.byte_start);
            let len = tok.surface.chars().count();

            Token {
                text: tok.surface.into_owned(),
                start,
                len: len as u32,
            }
        })
        .collect()
}

/// Dispatches to whichever CJK tokenizer backend is compiled in for `algorithm`. Each match
/// arm is individually feature-gated, so a language with no backend enabled simply falls
/// through to the catch-all [`Error::NoTokenizer`].
fn tokenize_cjk(text: &str, algorithm: Algorithm) -> Result<Vec<Token>, Error> {
    match algorithm {
        #[cfg(feature = "chinese-lindera")]
        Algorithm::Chinese => lindera_tokens(text, chinese::tokenizer()?, algorithm),
        #[cfg(all(feature = "chinese-icu", not(feature = "chinese-lindera")))]
        Algorithm::Chinese => Ok(tokenize_icu(
            text,
            WordSegmenter::new_auto(WordBreakInvariantOptions::default()),
        )),

        #[cfg(feature = "japanese-lindera")]
        Algorithm::Japanese => lindera_tokens(text, japanese::tokenizer()?, algorithm),
        #[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
        Algorithm::Japanese => Ok(tokenize_icu(
            text,
            WordSegmenter::new_auto(WordBreakInvariantOptions::default()),
        )),

        #[cfg(feature = "korean-lindera")]
        Algorithm::Korean => lindera_tokens(text, korean::tokenizer()?, algorithm),

        _ => Err(Error::NoTokenizer(algorithm)),
    }
}

/// Keeps only word-like segments (letters, numbers, ideographs), dropping spaces and punctuation.
#[cfg(feature = "icu")]
fn tokenize_icu(text: &str, segmenter: WordSegmenterBorrowed<'static>) -> Vec<Token> {
    let mut char_offset = char_offsets(text);
    let mut previous_end = 0;

    segmenter
        .segment_str(text)
        .iter_with_word_type()
        .filter_map(|(end, word_type)| {
            let start = std::mem::replace(&mut previous_end, end);

            word_type.is_word_like().then(|| {
                let slice = &text[start..end];

                Token {
                    text: slice.to_owned(),
                    start: char_offset(start),
                    len: slice.chars().count() as u32,
                }
            })
        })
        .collect()
}

/// Tokenizes text to a [`Vec`] of [`Token`]s.
///
/// # Parameters
///
/// - `text` - text to tokenize.
/// - `algorithm` - algorithm to use.
/// - `case_sensitive` - keep the letter case of words, otherwise tokens are lowercased. Only for non-CJK and non Southeast Asian algorithms.
///
/// # Returns
///
/// - [`Vec<Token>`] if tokenizer for `algorithm` was found.
/// - [`Error`] otherwise.
///
/// # Errors
///
/// - [`Error::NoTokenizer`] - no tokenizer was found. No tokenizers are enabled by default, you need to explicitly enable the desired ones with cargo features.
/// - [`Error::NoDictionary`] - a Lindera-backed CJK tokenizer has no usable dictionary: no path was set with `set_dictionary_path` (and no matching `*-embed-*` feature is enabled), or the path doesn't point at a valid dictionary.
///
/// # Example
///
/// ```
/// # #[cfg(feature = "snowball")]
/// # {
/// use language_tokenizer::{tokenize, Algorithm};
///
/// let text = "that's someone who can rizz just like a skibidi! zoomer slang rocks, 67";
/// let tokens = tokenize(text, Algorithm::English, false).unwrap();
///
/// assert_eq!(tokens, vec!["that", "someon", "who", "can", "rizz", "just", "like", "a", "skibidi", "zoomer", "slang", "rock", "67"])
/// # }
/// ```
///
pub fn tokenize(text: &str, algorithm: Algorithm, case_sensitive: bool) -> Result<Vec<Token>, Error> {
    if algorithm.is_snowball() {
        #[cfg(feature = "snowball")]
        return Ok(tokenize_snowball(text, algorithm, case_sensitive));
    } else if algorithm.is_cjk() {
        return tokenize_cjk(text, algorithm);
    } else if algorithm.is_southeast_asian() {
        #[cfg(feature = "southeast-asian")]
        return Ok(tokenize_icu(
            text,
            WordSegmenter::new_lstm(WordBreakInvariantOptions::default()),
        ));
    }

    Err(Error::NoTokenizer(algorithm))
}

fn uppercase_count(token: &Token) -> usize {
    token.text.chars().filter(|c| c.is_uppercase()).count()
}

/// One search of `needle` in `haystack`. `needle` is non-empty and not longer than `haystack`.
struct Matcher<'a> {
    haystack: &'a [Token],
    needle: &'a [Token],
    /// Lowercased haystack and needle texts, only built for permissive matching.
    lowercased: Option<(Vec<String>, Vec<String>)>,
}

impl<'a> Matcher<'a> {
    fn new(haystack: &'a [Token], needle: &'a [Token], algorithm: Algorithm, permissive: bool) -> Option<Self> {
        if needle.is_empty() || needle.len() > haystack.len() {
            return None;
        }

        let lowercase_all = |tokens: &[Token]| tokens.iter().map(|token| lowercase(&token.text, algorithm)).collect();

        Some(Self {
            haystack,
            needle,
            lowercased: permissive.then(|| (lowercase_all(haystack), lowercase_all(needle))),
        })
    }

    /// Token indices of the haystack where a match can start.
    const fn positions(&self) -> Range<usize> {
        0..self.haystack.len() - self.needle.len() + 1
    }

    /// Texts to compare for the needle token at `index`, with the match starting at `position`.
    fn texts(&self, position: usize, index: usize) -> (&str, &str) {
        match &self.lowercased {
            Some((haystack, needle)) => (&haystack[position + index], &needle[index]),
            None => (&self.haystack[position + index].text, &self.needle[index].text),
        }
    }

    /// Permissive matching requires each haystack token to have at least as many capitals as the needle token.
    fn capitals_allow(&self, window: &[Token]) -> bool {
        self.lowercased.is_none()
            || window
                .iter()
                .zip(self.needle)
                .all(|(a, b)| uppercase_count(a) >= uppercase_count(b))
    }

    /// Char offset and char length of `window` in the original text.
    const fn span(window: &[Token]) -> (u32, u32) {
        let offset = window[0].start;
        let last = &window[window.len() - 1];

        // Saturates for hand-built token lists whose starts don't ascend.
        (offset, (last.start + last.len).saturating_sub(offset))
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

    fn fuzzy(&self, position: usize, threshold: f64) -> Option<MatchResult> {
        let window = &self.haystack[position..position + self.needle.len()];
        let score = (0..window.len())
            .map(|index| {
                let (a, b) = self.texts(position, index);
                strsim::normalized_levenshtein(a, b)
            })
            .sum::<f64>()
            / window.len() as f64;

        (score >= threshold && self.capitals_allow(window)).then(|| {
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
/// - `permissive` - If `haystack` is more uppercased than `needle`, they will still match.
///
/// # Returns
///
/// - [`MatchResult`] if match is found.
/// - [`None`] otherwise.
///
/// # Example
///
/// ```
/// # #[cfg(feature = "snowball")]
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
/// - `permissive` - If `haystack` is more uppercased than `needle`, they will still match.
///
/// # Returns
///
/// - [`Vec`] of [MatchResult]s. If no matches were found, it is empty.
///
/// # Example
///
/// ```
/// # #[cfg(feature = "snowball")]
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

#[cfg(all(test, feature = "snowball"))]
mod tests {
    use super::normalize_punctuation;

    #[test]
    fn typographic_punctuation_maps_to_ascii() {
        // Dashes U+2010..U+2015 -> `-`, single quotes U+2018..U+201B -> `'`, double quotes U+201C..U+201F -> `"`.
        assert_eq!(
            "\u{2010}\u{2015}\u{2018}\u{2019}\u{201B}\u{201C}\u{201F}"
                .chars()
                .map(normalize_punctuation)
                .collect::<String>(),
            "--'''\"\""
        );
    }
}
