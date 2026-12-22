//! Count words, characters, sentences and paragraphs the way a word processor reports them.
//! [`count`] works on the surface text, not on stems, and keeps a word with an apostrophe whole (`l'homme`, `don't`).
//!
//! ```
//! use language_tokenizer::{Algorithm, CjkMode, count};
//!
//! let counts = count("Don't stop. It's l'homme!", Algorithm::None, CjkMode::Office).unwrap();
//!
//! assert_eq!((counts.words, counts.sentences, counts.chars_no_spaces), (4, 2, 22));
//! ```

use crate::{Algorithm, Error};
use unicode_segmentation::UnicodeSegmentation;

/// How [`count`] counts Chinese, Japanese and Korean words.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[non_exhaustive]
pub enum CjkMode {
    /// Like Word and `LibreOffice`: every Han character, kana and CJK punctuation mark is one word, anything else, Hangul
    /// included, is split at spaces.
    #[default]
    Office,
    /// With the dictionary or ICU backend of [`Algorithm::Chinese`], [`Algorithm::Japanese`] or
    /// [`Algorithm::Korean`], so that `飲んだ` is two words in Lindera and three in ICU. Other algorithms ignore it.
    Dictionary,
}

/// What [`count`] returns. Characters are grapheme clusters, so an emoji with a skin tone is one.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Counts {
    pub words: usize,
    /// Without line breaks.
    pub chars: usize,
    /// Without line breaks, spaces and zero-width separators.
    pub chars_no_spaces: usize,
    pub sentences: usize,
    /// Lines with a visible character, split at `\n`, `\r`, `\r\n` and U+2029.
    pub paragraphs: usize,
}

const fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{B}' | '\u{C}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Han, kana, bopomofo and full-width forms: a word each, with their punctuation, as in Word and `LibreOffice`.
/// Hangul is not here: it is split at spaces.
const fn is_asian(c: char) -> bool {
    matches!(
        c,
        '\u{2E80}'..='\u{2FDF}'
            | '\u{3001}'..='\u{312F}'
            | '\u{31C0}'..='\u{31FF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FF00}'..='\u{FF9F}'
            | '\u{FFE0}'..='\u{FFEE}'
            | '\u{20000}'..='\u{323AF}'
    )
}

/// Counts `text`.
///
/// `algorithm` picks the word segmenter: Thai, Lao, Khmer and Burmese need `southeast-asian`, and
/// `cjk` only matters for Chinese, Japanese and Korean. Every other algorithm, `None` included, splits at spaces.
///
/// # Errors
///
/// Returns [`Error::NoTokenizer`] when a Southeast Asian or [`CjkMode::Dictionary`] count has no backend compiled
/// in, or [`Error::NoDictionary`] if a Lindera dictionary cannot be loaded.
pub fn count(text: &str, algorithm: Algorithm, cjk: CjkMode) -> Result<Counts, Error> {
    let words = count_words(text, algorithm, cjk)?;

    let (mut chars, mut chars_no_spaces, mut sentences) = (0, 0, 0);
    // A sentence boundary inside a grapheme cluster (UAX #29 breaks after `։` before a Thai mark) is not one a reader
    // sees, so a sentence counts only where it starts a grapheme.
    // `unicode_sentences` yields subslices of `text`, so the pointer difference is the byte offset.
    let mut sentence_starts = text
        .unicode_sentences()
        .map(|sentence| sentence.as_ptr() as usize - text.as_ptr() as usize)
        .peekable();
    for (byte, grapheme) in text.grapheme_indices(true) {
        while let Some(start) = sentence_starts.next_if(|&start| start <= byte) {
            sentences += usize::from(start == byte);
        }
        let Some(first) = grapheme.chars().next() else {
            continue;
        };
        if is_line_break(first) {
            continue;
        }
        chars += 1;
        chars_no_spaces +=
            usize::from(!first.is_whitespace() && !matches!(first, '\u{200B}' | '\u{2060}' | '\u{FEFF}'));
    }

    let paragraphs = text
        .split(['\n', '\r', '\u{2029}'])
        .filter(|line| line.chars().any(|c| !c.is_whitespace()))
        .count();

    Ok(Counts {
        words,
        chars,
        chars_no_spaces,
        sentences,
        paragraphs,
    })
}

fn count_words(text: &str, algorithm: Algorithm, cjk: CjkMode) -> Result<usize, Error> {
    if algorithm.is_southeast_asian() {
        #[cfg(feature = "southeast-asian")]
        return Ok(crate::segmenter::tokenize_icu(text, false, true).len());
        #[cfg(not(feature = "southeast-asian"))]
        return Err(Error::NoTokenizer(algorithm));
    }

    if cjk == CjkMode::Dictionary && algorithm.is_cjk() {
        return crate::segmenter::tokenize_cjk(text, algorithm, true).map(|tokens| tokens.len());
    }

    // Spaces, line breaks and en and em dashes separate words, so `l'homme`, `e-mail`, `&` and `555-1234` are one word each.
    // Inside a chunk every Asian grapheme is a word and a run of the rest is one.
    let mut words = 0;
    for chunk in text.split(|c: char| c.is_whitespace() || matches!(c, '\u{2013}' | '\u{2014}')) {
        let mut in_run = false;
        for grapheme in chunk.graphemes(true) {
            if grapheme.chars().next().is_some_and(is_asian) {
                words += 1;
                in_run = false;
            } else if !in_run {
                words += 1;
                in_run = true;
            }
        }
    }
    Ok(words)
}

#[cfg(test)]
mod tests;
