#![cfg_attr(any(feature = "snowball", not(doctest)), doc = include_str!("../README.md"))]

#[cfg(all(feature = "snowball", feature = "system-snowball"))]
compile_error!("features `snowball` and `system-snowball` are mutually exclusive; enable only one");

#[cfg(all(feature = "icu", not(icu_backend)))]
use icu_segmenter as _;
#[cfg(all(feature = "lindera", not(lindera_backend)))]
use lindera as _;
#[cfg(all(feature = "lindera-bundle", not(lindera_backend)))]
use zip as _;
#[cfg(all(
    any(feature = "lindera", feature = "icu"),
    not(any(snowball_backend, lindera_backend, icu_backend))
))]
use {unicode_normalization as _, unicode_segmentation as _};

#[cfg(feature = "count")]
mod counter;
mod matcher;
mod segmenter;
#[cfg(snowball_backend)]
mod snowball;
mod types;

#[cfg(feature = "count")]
pub use counter::{CjkMode, Counts, count};
pub use matcher::{find_all_matches, find_match};
pub use segmenter::{set_dictionary_bundle, set_dictionary_path, set_japanese_embedded_dictionary};
pub use types::{Algorithm, Error, JapaneseDictionaryKind, MatchMode, MatchResult, Token, UnknownAlgorithm};

/// Converts ascending byte offsets in `text` to char offsets, counting each part of `text` only once.
#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
pub(crate) fn char_offsets(text: &str) -> impl FnMut(usize) -> u32 {
    let (mut last_byte, mut chars) = (0, 0);

    move |byte| {
        chars += text[last_byte..byte].chars().count();
        last_byte = byte;
        chars as u32
    }
}

#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
pub(crate) const fn normalize_punctuation(c: char) -> char {
    match c {
        '\u{2010}'..='\u{2015}' => '-',
        '\u{201C}'..='\u{201F}' => '"',
        '\u{2018}'..='\u{201B}' | '\u{02BC}' | '\u{05F3}' => '\'',
        _ => c,
    }
}

/// Quotes `input` for an error message, cutting it after 64 characters. Shared by the bindings.
#[doc(hidden)]
#[must_use]
pub fn preview_for_error(input: &str) -> String {
    const MAX_CHARS: usize = 64;
    let mut chars = input.chars();
    let prefix: String = chars.by_ref().take(MAX_CHARS).collect();
    if chars.next().is_some() {
        format!("{prefix:?}...")
    } else {
        format!("{input:?}")
    }
}

/// Tokenizes `text` according to `algorithm`.
///
/// # Parameters
///
/// - `text` - Text to tokenize.
/// - `algorithm` - [`Algorithm`] to tokenize with.
/// - `case_sensitive` - Whether tokens retain case.
///
/// # Errors
///
/// Returns [`Error::NoTokenizer`] when no tokenizer backend is compiled in for `algorithm` (or [`Algorithm::None`],
/// or an algorithm absent from the linked `system-snowball` library), or [`Error::NoDictionary`] if a Lindera CJK
/// dictionary cannot be loaded.
///
/// # Example
///
/// ```
/// # #[cfg(any(feature = "snowball", feature = "system-snowball"))]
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
        #[cfg(snowball_backend)]
        return snowball::tokenize(text, algorithm, case_sensitive);
    } else if algorithm.is_cjk() {
        return segmenter::tokenize_cjk(text, algorithm, case_sensitive);
    } else if algorithm.is_southeast_asian() {
        #[cfg(feature = "southeast-asian")]
        return Ok(segmenter::tokenize_icu(text, false, case_sensitive));
    }

    Err(Error::NoTokenizer(algorithm))
}

#[cfg(all(test, snowball_backend))]
mod tests;
