//! The values that go in and out: [`Algorithm`](crate::Algorithm) names a language,
//! [`Token`](crate::Token) is one word with its place in the text,
//! [`MatchMode`](crate::MatchMode) and [`MatchResult`](crate::MatchResult) drive a search, and
//! [`Error`](crate::Error) says why tokenizing failed.
//!
//! ```
//! use language_tokenizer::Algorithm;
//!
//! assert_eq!(Algorithm::from_name("english"), Some(Algorithm::English));
//! assert!(Algorithm::Japanese.is_cjk());
//! ```

use std::ffi::CStr;
use std::fmt;

const fn cstr_as_str(cstr: &'static CStr) -> &'static str {
    // SAFETY: Callers pass ASCII `CStr` literals, which are valid UTF-8.
    unsafe { std::str::from_utf8_unchecked(cstr.to_bytes()) }
}

#[cfg(feature = "serde")]
use serde::{
    de::{self, SeqAccess, Visitor},
    {Deserialize, Deserializer, Serialize, Serializer},
};

/// Which embedded Japanese dictionary to fall back to when no path is set via [`crate::set_dictionary_path`].
///
/// Multiple `japanese-lindera-embed-*` features may be enabled at once - which one is actually *used* is a runtime
/// choice, made via [`crate::set_japanese_embedded_dictionary`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(u8)]
#[non_exhaustive]
pub enum JapaneseDictionaryKind {
    Ipadic,
    IpadicNeologd,
    Unidic,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(into = "i8", try_from = "i8"))]
#[non_exhaustive]
#[repr(i8)]
pub enum Algorithm {
    None = -1,

    Arabic,
    Armenian,
    Basque,
    Catalan,
    Czech,
    Danish,
    Dutch,
    DutchPorter,
    EarlyModernEnglish,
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
    Persian,
    Polish,
    Porter,
    Portuguese,
    Romanian,
    Russian,
    Serbian,
    Sesotho,
    Spanish,
    Swedish,
    Tamil,
    Turkish,
    Ukrainian,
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
    #[must_use]
    pub const fn is_snowball(self) -> bool {
        !self.is_cjk() && !self.is_southeast_asian() && !matches!(self, Self::None)
    }

    #[must_use]
    pub const fn is_cjk(self) -> bool {
        matches!(self, Self::Japanese | Self::Chinese | Self::Korean)
    }

    #[must_use]
    pub const fn is_southeast_asian(self) -> bool {
        matches!(self, Self::Thai | Self::Burmese | Self::Lao | Self::Khmer)
    }

    const NAMES: [&CStr; 47] = [
        c"None",
        c"Arabic",
        c"Armenian",
        c"Basque",
        c"Catalan",
        c"Czech",
        c"Danish",
        c"Dutch",
        c"DutchPorter",
        c"EarlyModernEnglish",
        c"English",
        c"Esperanto",
        c"Estonian",
        c"Finnish",
        c"French",
        c"German",
        c"Greek",
        c"Hindi",
        c"Hungarian",
        c"Indonesian",
        c"Irish",
        c"Italian",
        c"Lithuanian",
        c"Lovins",
        c"Nepali",
        c"Norwegian",
        c"Persian",
        c"Polish",
        c"Porter",
        c"Portuguese",
        c"Romanian",
        c"Russian",
        c"Serbian",
        c"Sesotho",
        c"Spanish",
        c"Swedish",
        c"Tamil",
        c"Turkish",
        c"Ukrainian",
        c"Yiddish",
        c"Japanese",
        c"Chinese",
        c"Korean",
        c"Thai",
        c"Burmese",
        c"Lao",
        c"Khmer",
    ];

    /// Canonical ASCII NUL-terminated name of `self`.
    #[must_use]
    pub const fn c_name(self) -> &'static CStr {
        let index = (self as i8 + 1) as usize;
        Self::NAMES[index]
    }

    /// Canonical ASCII name of `self`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        cstr_as_str(self.c_name())
    }

    /// Parses an algorithm name case-insensitively (e.g. `"english"`, `"EarlyModernEnglish"`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let bytes = name.as_bytes();
        Self::NAMES.iter().enumerate().find_map(|(index, entry)| {
            if !entry.to_bytes().eq_ignore_ascii_case(bytes) {
                return None;
            }

            let raw = (index as isize - 1) as i8;
            Self::try_from(raw).ok()
        })
    }
}

impl fmt::Display for Algorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl From<Algorithm> for i8 {
    fn from(algorithm: Algorithm) -> Self {
        algorithm as Self
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct UnknownAlgorithm(pub i8);

impl fmt::Display for UnknownAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown algorithm discriminant: {}", self.0)
    }
}

impl std::error::Error for UnknownAlgorithm {}

impl Algorithm {
    /// Highest discriminant `TryFrom<i8>` accepts. Derived from `NAMES`; the assertion below ties it to the last variant, which keeps the transmute in `TryFrom<i8>` sound.
    pub const LAST_DISCRIMINANT: i8 = Self::NAMES.len() as i8 - 2;
}

const _: () = assert!(Algorithm::Khmer as i8 == Algorithm::LAST_DISCRIMINANT);

impl TryFrom<i8> for Algorithm {
    type Error = UnknownAlgorithm;

    fn try_from(value: i8) -> Result<Self, Self::Error> {
        if (Self::None as i8..=Self::LAST_DISCRIMINANT).contains(&value) {
            // SAFETY: `Algorithm` is `#[repr(i8)]` with contiguous discriminants from `None` (-1) to `Khmer` (45).
            Ok(unsafe { std::mem::transmute::<i8, Self>(value) })
        } else {
            Err(UnknownAlgorithm(value))
        }
    }
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[non_exhaustive]
pub enum Error {
    NoTokenizer(Algorithm),
    NoDictionary(Algorithm, String),
    /// A fuzzy [`MatchMode`] threshold that is not a finite number in `[0.0, 1.0]`.
    InvalidThreshold(f64),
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
            Self::InvalidThreshold(threshold) => {
                write!(f, "threshold must be a finite number in [0.0, 1.0], got {threshold}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Specifies mode for matching text in [`crate::find_match`] and [`crate::find_all_matches`] functions.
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
/// counterpart (or reach the threshold, if that is lower). Tokens over 256 characters only match if equal.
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

impl MatchMode {
    /// Returns `self` if its threshold is a finite number in `[0.0, 1.0]`. The matching functions treat any other
    /// threshold as matching nothing, so callers that take a mode from outside should check it first.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidThreshold`] for a threshold that is `NaN`, infinite or outside `[0.0, 1.0]`.
    pub fn validate(self) -> Result<Self, Error> {
        match self {
            Self::Fuzzy { threshold } | Self::Both { threshold } if !(0.0..=1.0).contains(&threshold) => {
                Err(Error::InvalidThreshold(threshold))
            }
            _ => Ok(self),
        }
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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

                Ok(seq
                    .next_element::<f64>()?
                    .map_or(MatchResult::Exact { offset, len }, |score| MatchResult::Fuzzy {
                        offset,
                        len,
                        score,
                    }))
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
