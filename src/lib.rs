#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![doc = include_str!("../README.md")]

#[cfg(icu_backend)]
use icu_segmenter::{WordSegmenter, options::WordBreakInvariantOptions};
#[cfg(lindera_backend)]
use lindera::{
    analysis::tokenizer::Tokenizer,
    dictionary::{load_dictionary, load_fs_dictionary},
    mode::Mode,
    segmenter::Segmenter,
};
#[cfg(feature = "serde")]
use serde::{
    de::{self, SeqAccess, Visitor},
    {Deserialize, Deserializer, Serialize, Serializer},
};
#[cfg(any(feature = "snowball", lindera_backend, icu_backend))]
use std::borrow::Cow;
use std::fmt;
use std::ops::Range;
#[cfg(lindera_backend)]
use std::{
    path::PathBuf,
    sync::{Mutex, OnceLock, PoisonError},
};
#[cfg(any(feature = "snowball", lindera_backend, icu_backend))]
use unicode_normalization::UnicodeNormalization;
#[cfg(any(lindera_backend, icu_backend))]
use unicode_normalization::{is_nfc, is_nfkc};
#[cfg(any(feature = "snowball", lindera_backend, icu_backend))]
use unicode_segmentation::UnicodeSegmentation;
#[cfg(feature = "snowball")]
use waken_snowball::{Algorithm as SnowballAlgorithm, stem};

/// Defines a CJK Lindera tokenizer: a lazily-built [`Tokenizer`] shared by all threads, which loads
/// its dictionary from the path set via [`set_dictionary_path`], falling back to `$embedded_uri`
/// (an `embedded://...` Lindera URI) if no path was set.
#[cfg(lindera_backend)]
macro_rules! lindera_language {
    ($module:ident, $algorithm:expr, $embedded_uri:expr) => {
        mod $module {
            use super::{
                Algorithm, Error, Mode, Mutex, OnceLock, PathBuf, PoisonError, Segmenter, Tokenizer, load_dictionary,
                load_fs_dictionary,
            };

            /// The configured dictionary path. Also held while loading, so the dictionary loads once, and
            /// settings can't change meanwhile.
            static DICTIONARY_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
            static TOKENIZER: OnceLock<Tokenizer> = OnceLock::new();

            /// Runs `set` only if the tokenizer isn't built yet, returns `false` otherwise.
            pub(crate) fn configure(set: impl FnOnce(&mut Option<PathBuf>)) -> bool {
                let mut path = DICTIONARY_PATH.lock().unwrap_or_else(PoisonError::into_inner);

                if TOKENIZER.get().is_some() {
                    return false;
                }

                set(&mut path);
                true
            }

            /// Returns this language's tokenizer, building it on first use.
            pub(crate) fn tokenizer() -> Result<&'static Tokenizer, Error> {
                if let Some(tokenizer) = TOKENIZER.get() {
                    return Ok(tokenizer);
                }

                let path = DICTIONARY_PATH.lock().unwrap_or_else(PoisonError::into_inner);

                if let Some(tokenizer) = TOKENIZER.get() {
                    return Ok(tokenizer);
                }

                let dictionary = path
                    .as_deref()
                    .map_or_else(
                        || {
                            load_dictionary($embedded_uri).map_err(|error| {
                                format!(
                                    "no dictionary path is set, and loading the embedded dictionary failed: {error}"
                                )
                            })
                        },
                        |path| load_fs_dictionary(path).map_err(|error| error.to_string()),
                    )
                    .map_err(|cause| Error::NoDictionary($algorithm, cause))?;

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
static JAPANESE_EMBEDDED_KIND: Mutex<Option<JapaneseDictionaryKind>> = Mutex::new(None);

/// Selects which embedded Japanese dictionary [`tokenize`] falls back to when no path is
/// set via [`set_dictionary_path`]. Selecting a `kind` whose `japanese-lindera-embed-*` feature
/// wasn't compiled in makes that fallback fail with [`Error::NoDictionary`].
///
/// The last call wins, until the Japanese dictionary is loaded. Returns `true` if `kind` was
/// applied.
#[cfg(feature = "japanese-lindera")]
pub fn set_japanese_embedded_dictionary(kind: JapaneseDictionaryKind) -> bool {
    japanese::configure(|_| {
        *JAPANESE_EMBEDDED_KIND.lock().unwrap_or_else(PoisonError::into_inner) = Some(kind);
    })
}

/// Resolves the embedded Japanese dictionary URI to fall back to: whichever kind
/// [`set_japanese_embedded_dictionary`] selected, or - if none was chosen - the best
/// dictionary actually compiled in, preferring `ipadic-neologd` > `unidic` > `ipadic`.
#[cfg(feature = "japanese-lindera")]
fn japanese_embedded_uri() -> &'static str {
    let selected = *JAPANESE_EMBEDDED_KIND.lock().unwrap_or_else(PoisonError::into_inner);
    let kind = selected.unwrap_or_else(|| {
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
/// `None` clears a previously set path. Without a path, the tokenizer falls back to its embedded
/// dictionary, if the crate was built with a matching `*-embed-*` feature - otherwise tokenizing
/// that language returns [`Error::NoDictionary`].
///
/// The last call wins, until that language's dictionary is loaded (by its first successful
/// [`tokenize`] call), so a wrong path can be corrected. Returns `true` if `path` was applied.
#[cfg(lindera_backend)]
pub fn set_dictionary_path(algorithm: Algorithm, path: Option<PathBuf>) -> bool {
    match algorithm {
        #[cfg(feature = "japanese-lindera")]
        Algorithm::Japanese => japanese::configure(|current| *current = path),
        #[cfg(feature = "chinese-lindera")]
        Algorithm::Chinese => chinese::configure(|current| *current = path),
        #[cfg(feature = "korean-lindera")]
        Algorithm::Korean => korean::configure(|current| *current = path),
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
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

impl fmt::Display for Algorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl From<Algorithm> for i8 {
    fn from(algorithm: Algorithm) -> Self {
        algorithm as Self
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnknownAlgorithm(pub i8);

impl fmt::Display for UnknownAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown algorithm discriminant: {}", self.0)
    }
}

impl std::error::Error for UnknownAlgorithm {}

impl TryFrom<i8> for Algorithm {
    type Error = UnknownAlgorithm;

    fn try_from(value: i8) -> Result<Self, Self::Error> {
        if (Self::None as i8..=Self::Khmer as i8).contains(&value) {
            // SAFETY: `Algorithm` is `#[repr(i8)]` with contiguous discriminants from `None` (-1) to `Khmer` (39).
            Ok(unsafe { std::mem::transmute::<i8, Self>(value) })
        } else {
            Err(UnknownAlgorithm(value))
        }
    }
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub enum Error {
    NoTokenizer(Algorithm),
    NoDictionary(Algorithm, String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTokenizer(algorithm) => write!(
                f,
                "No tokenizer found for algorithm {algorithm:?}, you might want to enable a crate feature that \
                 corresponds to desired language."
            ),
            Self::NoDictionary(algorithm, cause) => write!(
                f,
                "No dictionary loaded for algorithm {algorithm:?}: {cause}. Set its dictionary path before \
                 tokenizing, or check that the path points at a valid dictionary."
            ),
        }
    }
}

impl std::error::Error for Error {}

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
/// The fuzzy score is the average similarity of the tokens. Each token must also be at least half similar to its
/// counterpart (or reach the threshold, if that is lower).
///
/// Threshold should be in range of 0.0 and 1.0. Adjust threshold for your use case. Generally thresholds above 0.7-0.75 are fine, and generally you should use higher thresholds for smaller inputs.
///
#[derive(Clone, Copy, Debug)]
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
        match *self {
            Self::Exact => (0u8, 0.0f64),
            Self::Fuzzy { threshold } => (1, threshold),
            Self::Both { threshold } => (2, threshold),
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for MatchMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match <(u8, f64)>::deserialize(deserializer)? {
            (0, _) => Ok(Self::Exact),
            (1, threshold) => Ok(Self::Fuzzy { threshold }),
            (2, threshold) => Ok(Self::Both { threshold }),
            (tag, _) => Err(de::Error::custom(format!("invalid MatchMode tag: {tag}"))),
        }
    }
}

/// Converts ascending byte offsets in `text` to char offsets, counting each part of `text` only once.
#[cfg(any(feature = "snowball", lindera_backend, icu_backend))]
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
        '\u{2018}'..='\u{201B}' | '\u{02BC}' | '\u{05F3}' => '\'',
        _ => c,
    }
}

/// Lowercases `word` by the language rules of `algorithm`.
fn lowercase(word: &str, algorithm: Algorithm) -> String {
    match algorithm {
        // Turkish lowercases `I` to dotless `ı`, and `İ` to `i`.
        Algorithm::Turkish => {
            let mut out = String::with_capacity(word.len());
            for c in word.chars() {
                match c {
                    'I' => out.push('ı'),
                    'İ' => out.push('i'),
                    _ => out.extend(c.to_lowercase()),
                }
            }
            out
        }
        // Irish hyphenates a lowercase `n` or `t` mutation before a capital vowel: `nAthair` is `n-athair`.
        Algorithm::Irish => match word.as_bytes().first() {
            Some(&(b'n' | b't')) if word[1..].starts_with(['A', 'E', 'I', 'O', 'U', 'Á', 'É', 'Í', 'Ó', 'Ú']) => {
                format!("{}-{}", &word[..1], word[1..].to_lowercase())
            }
            _ => word.to_lowercase(),
        },
        // A final sigma is the same letter, and the stemmer writes it as `σ`.
        Algorithm::Greek => {
            let mut out = String::with_capacity(word.len());
            for c in word.chars().flat_map(char::to_lowercase) {
                out.push(if c == 'ς' { 'σ' } else { c });
            }
            out
        }
        // The `և` ligature normalizes to `եւ`, but capitalizes as `Եվ`.
        Algorithm::Armenian => {
            let mut out = String::with_capacity(word.len());
            let mut chars = word.chars().flat_map(char::to_lowercase).peekable();
            while let Some(c) = chars.next() {
                if c == 'և' || (c == 'ե' && chars.next_if_eq(&'ւ').is_some()) {
                    out.push_str("եվ");
                } else {
                    out.push(c);
                }
            }
            out
        }
        _ => word.to_lowercase(),
    }
}

#[cfg(feature = "snowball")]
const fn serbian_digraph(c: char) -> Option<(char, char)> {
    match c {
        'Љ' | 'љ' => Some(('l', 'j')),
        'Њ' | 'њ' => Some(('n', 'j')),
        'Џ' | 'џ' => Some(('d', 'ž')),
        _ => None,
    }
}

/// Copies the capitals of `original` onto `stemmed`, character by character. `lowercased` is what was stemmed.
#[cfg(feature = "snowball")]
fn restore_case(stemmed: &str, original: &str, lowercased: &str, algorithm: Algorithm) -> String {
    let mut original = original.chars();

    // Stemmers that drop a prefix (Indonesian, Dutch) leave the stem further into the word. Irish is aligned below.
    // shortcut: a stem that also changes letters isn't found, and takes capitals from the start of the word.
    if algorithm != Algorithm::Irish
        && let Some(at) = lowercased.find(stemmed)
    {
        for c in lowercased[..at].chars() {
            if c != '\u{307}' || original.clone().next() == Some('\u{307}') {
                original.next();
            }
        }
    }

    let mut stemmed_chars = stemmed.chars().peekable();
    let mut restored = String::with_capacity(stemmed.len());

    while let Some(c) = stemmed_chars.next() {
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
            // German stemming expands `ß` into `ss`, so both letters come from it.
            Some(source @ ('ß' | 'ẞ')) if c == 's' && stemmed_chars.next_if_eq(&'s').is_some() => {
                restored.push_str(if source == 'ẞ' { "SS" } else { "ss" });
            }
            // Serbian stemming transliterates `љ`, `њ` and `џ` into two Latin letters.
            Some(source)
                if algorithm == Algorithm::Serbian
                    && serbian_digraph(source)
                        .is_some_and(|(first, second)| c == first && stemmed_chars.next_if_eq(&second).is_some()) =>
            {
                let (_, second) = serbian_digraph(source).unwrap();
                if source.is_uppercase() {
                    let shout = original.clone().next().map_or_else(
                        || restored.chars().next_back().is_some_and(char::is_uppercase),
                        char::is_uppercase,
                    );
                    restored.extend(c.to_uppercase());
                    if shout {
                        restored.extend(second.to_uppercase());
                    } else {
                        restored.push(second);
                    }
                } else {
                    restored.push(c);
                    restored.push(second);
                }
            }
            // `ß` uppercases to `SS`, keep the single capital letter instead.
            Some('ẞ') if c == 'ß' => restored.push('ẞ'),
            Some('İ') if c == 'i' => {
                stemmed_chars.next_if_eq(&'\u{307}');
                restored.push('İ');
            }
            Some(source) if source.is_uppercase() => restored.extend(c.to_uppercase()),
            _ => restored.push(c),
        }

        // German stemming reads `ae`, `oe` and `ue` as umlauts and strips those, so the `e` has no letter of its own.
        if algorithm == Algorithm::German
            && matches!(c, 'a' | 'o' | 'u')
            && matches!(original.clone().next(), Some('e' | 'E'))
            && stemmed_chars.peek() != Some(&'e')
        {
            original.next();
        }
    }

    restored
}

/// Drops an elided word, which the stemmer leaves attached: `l'amico` is `amico`.
#[cfg(feature = "snowball")]
fn strip_elision(word: &str, algorithm: Algorithm) -> &str {
    let elided: &[&str] = match algorithm {
        Algorithm::Italian => &[
            "agl", "all", "anch", "bell", "c", "coll", "com", "d", "dagl", "dall", "degl", "dell", "dov", "gl", "l",
            "m", "negl", "nell", "nient", "pell", "quand", "quell", "quest", "s", "sant", "senz", "sugl", "sull", "t",
            "tutt", "un", "v",
        ],
        Algorithm::Catalan => &["d", "l", "m", "n", "s", "t"],
        // The French stemmer drops the shorter elisions itself.
        Algorithm::French => &["jusqu", "lorsqu", "puisqu", "quoiqu"],
        Algorithm::Yiddish => &["כ", "מ", "ס"],
        _ => return word,
    };

    match word.split_once('\'') {
        Some((prefix, rest)) if !rest.is_empty() && elided.iter().any(|e| e.eq_ignore_ascii_case(prefix)) => rest,
        _ => word,
    }
}

/// Whether `word` is the Irish `n` or `t` mutation of the vowel-initial word after it, as in `n-athair`.
/// The capitalized spelling `nAthair` stems the prefix away, so the hyphenated one drops it too.
#[cfg(feature = "snowball")]
fn is_irish_prefix(word: &str, following: &str) -> bool {
    let mut following = following.chars();

    matches!(word, "n" | "t" | "N" | "T")
        && following.next().map(normalize_punctuation) == Some('-')
        && following.next().is_some_and(|c| "aeiouáéíóúAEIOUÁÉÍÓÚ".contains(c))
}

#[cfg(feature = "snowball")]
fn snowball_algorithm(algorithm: Algorithm) -> SnowballAlgorithm {
    match algorithm {
        Algorithm::Arabic => SnowballAlgorithm::Arabic,
        Algorithm::Armenian => SnowballAlgorithm::Armenian,
        Algorithm::Basque => SnowballAlgorithm::Basque,
        Algorithm::Catalan => SnowballAlgorithm::Catalan,
        Algorithm::Danish => SnowballAlgorithm::Danish,
        Algorithm::Dutch => SnowballAlgorithm::Dutch,
        Algorithm::DutchPorter => SnowballAlgorithm::DutchPorter,
        Algorithm::English => SnowballAlgorithm::English,
        Algorithm::Esperanto => SnowballAlgorithm::Esperanto,
        Algorithm::Estonian => SnowballAlgorithm::Estonian,
        Algorithm::Finnish => SnowballAlgorithm::Finnish,
        Algorithm::French => SnowballAlgorithm::French,
        Algorithm::German => SnowballAlgorithm::German,
        Algorithm::Greek => SnowballAlgorithm::Greek,
        Algorithm::Hindi => SnowballAlgorithm::Hindi,
        Algorithm::Hungarian => SnowballAlgorithm::Hungarian,
        Algorithm::Indonesian => SnowballAlgorithm::Indonesian,
        Algorithm::Irish => SnowballAlgorithm::Irish,
        Algorithm::Italian => SnowballAlgorithm::Italian,
        Algorithm::Lithuanian => SnowballAlgorithm::Lithuanian,
        Algorithm::Lovins => SnowballAlgorithm::Lovins,
        Algorithm::Nepali => SnowballAlgorithm::Nepali,
        Algorithm::Norwegian => SnowballAlgorithm::Norwegian,
        Algorithm::Porter => SnowballAlgorithm::Porter,
        Algorithm::Portuguese => SnowballAlgorithm::Portuguese,
        Algorithm::Romanian => SnowballAlgorithm::Romanian,
        Algorithm::Russian => SnowballAlgorithm::Russian,
        Algorithm::Serbian => SnowballAlgorithm::Serbian,
        Algorithm::Spanish => SnowballAlgorithm::Spanish,
        Algorithm::Swedish => SnowballAlgorithm::Swedish,
        Algorithm::Tamil => SnowballAlgorithm::Tamil,
        Algorithm::Turkish => SnowballAlgorithm::Turkish,
        Algorithm::Yiddish => SnowballAlgorithm::Yiddish,
        _ => unreachable!(),
    }
}

/// Longer words are kept unstemmed.
// shortcut: some stemmers take quadratic time in the word length, no real word comes close to this.
#[cfg(feature = "snowball")]
const MAX_STEMMED_BYTES: usize = 1000;

#[cfg(feature = "snowball")]
fn tokenize_snowball(text: &str, algorithm: Algorithm, case_sensitive: bool) -> Vec<Token> {
    let snowball_algorithm = snowball_algorithm(algorithm);
    // U+201A and U+201B are 3-byte single quotes that UAX #29 otherwise splits at before `normalize_punctuation`.
    let segment_text: Cow<str> = if text.contains(['\u{201A}', '\u{201B}']) {
        Cow::Owned(text.replace(['\u{201A}', '\u{201B}'], "\u{2019}"))
    } else {
        Cow::Borrowed(text)
    };
    let mut char_offset = char_offsets(text);
    let mut tokens = Vec::new();

    // Iterate over ORIGINAL text with byte indices
    for (byte_start, segmented_word) in segment_text.unicode_word_indices() {
        let word = &text[byte_start..byte_start + segmented_word.len()];
        let is_apostrophe = |c| normalize_punctuation(c) == '\'';
        let unprefixed = word.trim_start_matches(is_apostrophe);
        let trimmed = unprefixed.trim_end_matches(is_apostrophe);

        if !trimmed.chars().any(char::is_alphanumeric) {
            continue;
        }

        if algorithm == Algorithm::Irish && is_irish_prefix(word, &text[byte_start + word.len()..]) {
            continue;
        }

        // Compute character offsets safely
        let trimmed_start = byte_start + word.len() - unprefixed.len();
        let start = char_offset(trimmed_start);
        let len = trimmed.chars().count();

        // Normalize + stem ONLY the token text. Stemmers expect lowercase input.
        // Soft hyphens, joiners and stress marks don't change which word it is.
        let mut normalized = String::with_capacity(trimmed.len());
        for c in trimmed.nfkc() {
            match c {
                '\u{AD}' | '\u{200C}' | '\u{200D}' | '\u{2060}' | '\u{FEFF}' => {}
                // Russian stress marks. A grave one composes with `е` and `и`.
                '\u{300}' | '\u{301}' if algorithm == Algorithm::Russian => {}
                '\u{400}' if algorithm == Algorithm::Russian => normalized.push('Е'),
                '\u{450}' if algorithm == Algorithm::Russian => normalized.push('е'),
                '\u{40D}' if algorithm == Algorithm::Russian => normalized.push('И'),
                '\u{45D}' if algorithm == Algorithm::Russian => normalized.push('и'),
                // Armenian emphasis, exclamation and question marks are written inside words.
                '\u{55B}' | '\u{55C}' | '\u{55E}' if algorithm == Algorithm::Armenian => {}
                // Yiddish digraphs aren't decomposed by NFKC, and the stemmer expects paired letters before vowels.
                '\u{5F0}' if algorithm == Algorithm::Yiddish => normalized.push_str("וו"),
                '\u{5F1}' if algorithm == Algorithm::Yiddish => normalized.push_str("וי"),
                '\u{5F2}' if algorithm == Algorithm::Yiddish => normalized.push_str("יי"),
                _ => normalized.push(normalize_punctuation(c)),
            }
        }

        // Compatibility ligatures such as `ﷺ` normalize into several words.
        for mut part in normalized.unicode_words() {
            let (mut part_start, mut part_len) = (start, len as u32);

            // Esperanto shortens `la` to `l'`, with or without a space after the apostrophe.
            if algorithm == Algorithm::Esperanto
                && let Some(rest) = part.strip_prefix("l'").or_else(|| part.strip_prefix("L'"))
                && !rest.is_empty()
            {
                tokens.push(Token {
                    text: if case_sensitive && part.starts_with('L') {
                        "La".to_owned()
                    } else {
                        "la".to_owned()
                    },
                    start: part_start,
                    len: 1,
                });
                if part_len > 2 {
                    part_start += 2;
                    part_len -= 2;
                }
                part = rest;
            }

            let bare = strip_elision(part, algorithm);
            let lowercased = if algorithm == Algorithm::Esperanto
                && matches!(trimmed, "l" | "L")
                && text[trimmed_start + trimmed.len()..].starts_with(is_apostrophe)
            {
                "la".to_owned()
            } else {
                lowercase(bare, algorithm)
            };

            // Some stemmers strip a whole word (Nepali `छ`, Porter `s`), which then stays as it is.
            let stemmed = (lowercased.len() <= MAX_STEMMED_BYTES)
                .then(|| stem(snowball_algorithm, &lowercased))
                .filter(|stemmed| !stemmed.is_empty());

            let token_text = match stemmed {
                Some(stemmed) if case_sensitive => restore_case(&stemmed, bare, &lowercased, algorithm),
                Some(stemmed) => stemmed.into_owned(),
                None if case_sensitive => bare.to_owned(),
                None => lowercased,
            };

            tokens.push(Token {
                text: token_text,
                start: part_start,
                len: part_len,
            });
        }
    }

    tokens
}

/// Text normalized for a CJK or Southeast Asian segmenter, able to map its byte ranges back onto the original.
#[cfg(any(lindera_backend, icu_backend))]
struct Normalized<'a> {
    original: &'a str,
    text: Cow<'a, str>,
    /// Byte offsets in `text` and `original` where each grapheme starts. Empty if `text` is the original.
    starts: Vec<(usize, usize)>,
}

#[cfg(any(lindera_backend, icu_backend))]
impl<'a> Normalized<'a> {
    /// `compatibility` selects NFKC, which folds full-width and half-width forms (for CJK). Otherwise NFC is used,
    /// since NFKC would split the Thai and Lao `am` vowel, which segmenters need in one piece.
    fn new(original: &'a str, compatibility: bool) -> Self {
        let unchanged = if compatibility {
            is_nfkc(original)
        } else {
            is_nfc(original) && !original.contains(['\u{E4D}', '\u{ECD}'])
        };

        if unchanged {
            return Self {
                original,
                text: Cow::Borrowed(original),
                starts: Vec::new(),
            };
        }

        let mut text = String::with_capacity(original.len());
        let mut starts = Vec::with_capacity(original.len() / 3);

        // Normalization combines across graphemes only for half-width Hangul `L + V` pairs; otherwise each maps back on its own.
        let mut graphemes = original.grapheme_indices(true).peekable();
        while let Some((start, mut grapheme)) = graphemes.next() {
            if compatibility
                && grapheme.starts_with(|c| matches!(c, '\u{FFA1}'..='\u{FFBE}'))
                && let Some(&(_, next)) = graphemes.peek()
                && next.starts_with(|c| matches!(c, '\u{FFC2}'..='\u{FFDC}'))
            {
                graphemes.next();
                grapheme = &original[start..start + grapheme.len() + next.len()];
            }

            let am = if compatibility {
                None
            } else {
                compose_am(&mut text, grapheme)
            };
            let (at, span_start) = am.map_or((text.len(), start), |(_, _, back)| {
                (text.len() - (back - 3), start - back)
            });
            if starts.last().is_none_or(|&(prev_at, _)| prev_at < at) {
                starts.push((at, span_start));
            }

            if let Some((am, rest, _)) = am {
                text.push(am);
                grapheme = rest;
            }

            if !compatibility {
                text.extend(grapheme.nfc());
            } else if grapheme.starts_with(|c| matches!(c, '\u{3130}'..='\u{318F}')) {
                // NFKC turns standalone Hangul letters (`ㅋㅋ`) into joining ones, which dictionaries don't list.
                text.push_str(grapheme);
            } else {
                text.extend(grapheme.nfkc());
            }
        }

        Self {
            original,
            text: Cow::Owned(text),
            starts,
        }
    }

    /// The bytes of the original text that the non-empty `range` of the normalized text came from.
    fn source_range(&self, range: Range<usize>) -> Range<usize> {
        if self.starts.is_empty() {
            return range;
        }

        // The grapheme at `index`: its bytes in the original, and whether normalization left them as they were.
        let grapheme = |index: usize| {
            let (at, start) = self.starts[index];
            let (next_at, end) = self
                .starts
                .get(index + 1)
                .map_or((self.text.len(), self.original.len()), |&next| next);

            (at, start..end, self.text[at..next_at] == self.original[start..end])
        };

        // The first grapheme starts at 0, so at least one precedes any offset. Offsets inside an unchanged
        // grapheme map exactly, since segmenters may split it, others widen to the whole grapheme.
        let (at, source, unchanged) = grapheme(self.starts.partition_point(|&(at, _)| at <= range.start) - 1);
        let start = if unchanged {
            source.start + (range.start - at)
        } else {
            source.start
        };

        let (at, source, unchanged) = grapheme(self.starts.partition_point(|&(at, _)| at < range.end) - 1);
        let end = if unchanged {
            source.start + (range.end - at)
        } else {
            source.end
        };

        start..end
    }

    /// Builds tokens from ascending byte ranges of the normalized text, positioned in the original one.
    /// A segment's own text, if given, replaces the one in its range.
    fn tokens(&self, segments: impl Iterator<Item = (Range<usize>, Option<String>)>) -> Vec<Token> {
        let mut char_offset = char_offsets(self.original);

        segments
            .map(|(range, replacement)| {
                let source = self.source_range(range.clone());

                Token {
                    text: replacement.unwrap_or_else(|| self.text[range].to_owned()),
                    start: char_offset(source.start),
                    len: self.original[source].chars().count() as u32,
                }
            })
            .collect()
    }
}

/// If `grapheme` is the Thai or Lao `aa` vowel completing a decomposed `am` (nikhahit, optional tone mark, `aa`),
/// removes the nikhahit from `text` and returns the `am` letter to push, the rest of the grapheme, and how many
/// preceding bytes of the original text belonged to the nikhahit (and tone mark).
#[cfg(any(lindera_backend, icu_backend))]
fn compose_am<'a>(text: &mut String, grapheme: &'a str) -> Option<(char, &'a str, usize)> {
    let mut rest = grapheme.chars();
    let (nikhahit, tones, am) = match rest.next()? {
        '\u{E32}' => ('\u{E4D}', '\u{E48}'..='\u{E4B}', '\u{E33}'),
        '\u{EB2}' => ('\u{ECD}', '\u{EC8}'..='\u{ECB}', '\u{EB3}'),
        _ => return None,
    };

    let mut tail = text.char_indices().rev();
    let (mut at, mut c) = tail.next()?;
    let back = if tones.contains(&c) {
        (at, c) = tail.next()?;
        6
    } else {
        3
    };

    (c == nikhahit).then(|| {
        text.remove(at);
        (am, rest.as_str(), back)
    })
}

/// The dictionary form of a Japanese token, such as `飲む` for `飲ん`, normalized like the other token texts.
/// `None` if the dictionary lists none, as for unknown words.
#[cfg(lindera_backend)]
fn base_form(token: &mut lindera::token::Token) -> Option<String> {
    let schema = &token.dictionary.metadata.dictionary_schema;
    // IPADIC names it the former way, UniDic the latter.
    let field = schema
        .get_field_index("base_form")
        .or_else(|| schema.get_field_index("orthographic_base_form"))?;

    // Details leave out the surface, context ids and cost, which lead every schema.
    token
        .details_iter()
        .nth(field.checked_sub(4)?)
        .filter(|&form| !matches!(form, "" | "*"))
        .map(|form| form.nfkc().collect())
}

/// Keeps only tokens with a letter or number, dropping spaces and punctuation. Japanese tokens take their base form.
///
/// A Lindera tokenize failure means the dictionary is unusable, reported as [`Error::NoDictionary`].
#[cfg(lindera_backend)]
fn lindera_tokens(text: &str, tokenizer: &Tokenizer, algorithm: Algorithm) -> Result<Vec<Token>, Error> {
    let normalized = Normalized::new(text, true);
    let mut tokens = tokenizer
        .tokenize(&normalized.text)
        .map_err(|error| Error::NoDictionary(algorithm, error.to_string()))?;

    Ok(normalized.tokens(
        tokens
            .iter_mut()
            .filter(|token| token.surface.chars().any(char::is_alphanumeric))
            .map(|token| {
                let replacement = (algorithm == Algorithm::Japanese).then(|| base_form(token)).flatten();

                (token.byte_start..token.byte_end, replacement)
            }),
    ))
}

/// Dispatches to whichever CJK tokenizer backend is compiled in for `algorithm`. Each match
/// arm is individually feature-gated, so a language with no backend enabled simply falls
/// through to the catch-all [`Error::NoTokenizer`].
#[cfg_attr(
    not(any(lindera_backend, feature = "japanese-icu", feature = "chinese-icu")),
    allow(unused_variables)
)]
fn tokenize_cjk(text: &str, algorithm: Algorithm) -> Result<Vec<Token>, Error> {
    match algorithm {
        #[cfg(feature = "chinese-lindera")]
        Algorithm::Chinese => lindera_tokens(text, chinese::tokenizer()?, algorithm),
        #[cfg(all(feature = "chinese-icu", not(feature = "chinese-lindera")))]
        Algorithm::Chinese => Ok(tokenize_icu(text, true)),

        #[cfg(feature = "japanese-lindera")]
        Algorithm::Japanese => lindera_tokens(text, japanese::tokenizer()?, algorithm),
        #[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
        Algorithm::Japanese => Ok(tokenize_icu(text, true)),

        #[cfg(feature = "korean-lindera")]
        Algorithm::Korean => lindera_tokens(text, korean::tokenizer()?, algorithm),

        _ => Err(Error::NoTokenizer(algorithm)),
    }
}

/// Keeps only word-like segments (letters, numbers, ideographs), dropping spaces and punctuation.
/// See [`Normalized::new`] for `compatibility`.
#[cfg(icu_backend)]
fn tokenize_icu(text: &str, compatibility: bool) -> Vec<Token> {
    let normalized = Normalized::new(text, compatibility);
    let segmenter = WordSegmenter::new_auto(WordBreakInvariantOptions::default());
    let mut previous_end = 0;

    normalized.tokens(
        segmenter
            .segment_str(&normalized.text)
            .iter_with_word_type()
            .filter_map(|(end, word_type)| {
                let start = std::mem::replace(&mut previous_end, end);

                // The segmenter counts underscores and the like as words.
                (word_type.is_word_like() && normalized.text[start..end].chars().any(char::is_alphanumeric))
                    .then_some((start..end, None))
            }),
    )
}

/// Tokenizes text to a [`Vec`] of [`Token`]s.
///
/// # Parameters
///
/// - `text` - text to tokenize.
/// - `algorithm` - algorithm to use.
/// - `case_sensitive` - keep the letter case of words, otherwise tokens are lowercased. Only for non-CJK and non Southeast Asian algorithms.
///
/// Token texts are Unicode-normalized (stemmed by Snowball, or the dictionary base form for Lindera Japanese), while [`Token::start`] and [`Token::len`] refer to
/// `text` as it was passed. Punctuation and spaces produce no tokens. A single character that normalizes into several
/// words, such as `㍿`, gives each of them its position, so such tokens overlap.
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
#[cfg_attr(not(feature = "snowball"), allow(unused_variables))]
pub fn tokenize(text: &str, algorithm: Algorithm, case_sensitive: bool) -> Result<Vec<Token>, Error> {
    if algorithm.is_snowball() {
        #[cfg(feature = "snowball")]
        return Ok(tokenize_snowball(text, algorithm, case_sensitive));
    } else if algorithm.is_cjk() {
        return tokenize_cjk(text, algorithm);
    } else if algorithm.is_southeast_asian() {
        #[cfg(feature = "southeast-asian")]
        return Ok(tokenize_icu(text, false));
    }

    Err(Error::NoTokenizer(algorithm))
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
        count(haystack) >= count(needle)
    }
}

/// In fuzzy matching, every token must score at least this much (or the threshold, if lower), so that a long phrase
/// can't average away a wholly different word.
const MIN_TOKEN_SCORE: f64 = 0.5;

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
        if !self.capitals_allow(window) {
            return None;
        }

        let floor = threshold.min(MIN_TOKEN_SCORE);
        let score = (0..window.len())
            .map(|index| {
                let (a, b) = self.texts(position, index);
                let similarity = if a == b {
                    1.0
                } else {
                    strsim::normalized_levenshtein(a, b)
                };
                (similarity >= floor).then_some(similarity)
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
/// - `permissive` - Ignores case, as long as `haystack` is capitalized wherever `needle` is.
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
        // Dashes U+2010..U+2015 -> `-`, single quotes U+2018..U+201B / U+05F3 -> `'`, double quotes U+201C..U+201F -> `"`.
        assert_eq!(
            "\u{2010}\u{2015}\u{2018}\u{2019}\u{201B}\u{05F3}\u{201C}\u{201F}"
                .chars()
                .map(normalize_punctuation)
                .collect::<String>(),
            "--''''\"\""
        );
    }
}
