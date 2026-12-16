//! Normalize, split and stem text with the Snowball algorithms.
//!
//! This module is internal. Its effect shows in what [`tokenize`](crate::tokenize) returns for a
//! Snowball language.
//!
//! ```
//! # #[cfg(any(feature = "snowball", feature = "system-snowball"))]
//! # {
//! use language_tokenizer::{Algorithm, tokenize};
//!
//! let tokens = tokenize("running foxes", Algorithm::English, false).unwrap();
//! assert_eq!(tokens, vec!["run", "fox"]);
//! # }
//! ```

#[cfg(not(system_snowball))]
use std::alloc::{Layout, handle_alloc_error};
use std::borrow::Cow;
use std::cell::Cell;
use std::ffi::c_int;
#[cfg(system_snowball)]
use std::ffi::{CStr, c_char};
use std::ptr::NonNull;
use std::slice;

use unicode_segmentation::UnicodeSegmentation;

use crate::matcher::lowercase_into;
use crate::segmenter::Normalized;
use crate::types::{Algorithm, Error, Token};
use crate::{char_offsets, normalize_punctuation};

const SNOWBALL_COUNT: usize = 39;

const _: () = {
    assert!(Algorithm::Arabic as i8 == 0);
    assert!(Algorithm::Yiddish as i8 == 38);
};

#[cfg(not(system_snowball))]
mod backend {
    use super::{Layout, NonNull, c_int, handle_alloc_error, slice};

    #[repr(C)]
    pub struct Handle([u8; 0]);

    unsafe extern "C" {
        fn lt_snowball_new(index: c_int) -> *mut Handle;
        fn lt_snowball_delete(index: c_int, env: *mut Handle);
        fn lt_snowball_stem(
            index: c_int,
            env: *mut Handle,
            word: *const u8,
            size: c_int,
            out_ptr: *mut *const u8,
            out_len: *mut usize,
        ) -> bool;
    }

    pub fn new(_slot: usize, index: c_int) -> Option<NonNull<Handle>> {
        // SAFETY: `index` is in `0..SNOWBALL_COUNT`, matching `MODULES` in `snowball_shim.c`.
        let ptr = unsafe { lt_snowball_new(index) };
        Some(NonNull::new(ptr).unwrap_or_else(|| handle_alloc_error(Layout::new::<u8>())))
    }

    /// # Safety
    /// `ptr` must be a live handle created for `index` and never used again after this call.
    pub unsafe fn delete(index: c_int, ptr: NonNull<Handle>) {
        // SAFETY: Caller guarantees unique ownership and valid `index`.
        unsafe { lt_snowball_delete(index, ptr.as_ptr()) };
    }

    /// # Safety
    /// `handle` must be exclusively borrowed for `index`, and caller bounds `word.len()` by `MAX_STEMMED_BYTES`.
    pub unsafe fn stem<'a>(index: c_int, handle: NonNull<Handle>, word: &str) -> Option<&'a str> {
        let size = c_int::try_from(word.len()).expect("caller bounds word by MAX_STEMMED_BYTES");
        let mut out_ptr = std::ptr::null();
        let mut out_len = 0;

        // SAFETY: `handle` is exclusively borrowed, `word` is valid for `size` bytes, and Snowball's UTF-8 stemmers
        // preserve valid UTF-8 with `env->p` remaining valid until the next call or delete.
        unsafe {
            if !lt_snowball_stem(
                index,
                handle.as_ptr(),
                word.as_ptr(),
                size,
                &raw mut out_ptr,
                &raw mut out_len,
            ) {
                return None;
            }
            Some(if out_len == 0 {
                ""
            } else {
                std::str::from_utf8_unchecked(slice::from_raw_parts(out_ptr, out_len))
            })
        }
    }
}

#[cfg(system_snowball)]
mod backend {
    use super::{CStr, NonNull, SNOWBALL_COUNT, c_char, c_int, slice};

    // Must stay in exact lockstep with `Algorithm` (`0..39`) and `build.rs`.
    const ALGORITHM_NAMES: [&CStr; SNOWBALL_COUNT] = [
        c"arabic",
        c"armenian",
        c"basque",
        c"catalan",
        c"czech",
        c"danish",
        c"dutch",
        c"dutch_porter",
        c"earlymodernenglish",
        c"english",
        c"esperanto",
        c"estonian",
        c"finnish",
        c"french",
        c"german",
        c"greek",
        c"hindi",
        c"hungarian",
        c"indonesian",
        c"irish",
        c"italian",
        c"lithuanian",
        c"lovins",
        c"nepali",
        c"norwegian",
        c"persian",
        c"polish",
        c"porter",
        c"portuguese",
        c"romanian",
        c"russian",
        c"serbian",
        c"sesotho",
        c"spanish",
        c"swedish",
        c"tamil",
        c"turkish",
        c"ukrainian",
        c"yiddish",
    ];

    #[repr(C)]
    pub struct Handle([u8; 0]);

    unsafe extern "C" {
        fn sb_stemmer_new(algorithm: *const c_char, charenc: *const c_char) -> *mut Handle;
        fn sb_stemmer_delete(stemmer: *mut Handle);
        fn sb_stemmer_stem(stemmer: *mut Handle, word: *const u8, size: c_int) -> *const u8;
        fn sb_stemmer_length(stemmer: *mut Handle) -> c_int;
    }

    pub fn new(slot: usize, _index: c_int) -> Option<NonNull<Handle>> {
        // SAFETY: `slot < SNOWBALL_COUNT` and both pointers refer to static NUL-terminated ASCII C strings.
        NonNull::new(unsafe { sb_stemmer_new(ALGORITHM_NAMES[slot].as_ptr(), c"UTF_8".as_ptr()) })
    }

    /// # Safety
    /// `ptr` must be a live handle created by `sb_stemmer_new` and never used again after this call.
    pub unsafe fn delete(_index: c_int, ptr: NonNull<Handle>) {
        // SAFETY: Caller guarantees unique ownership.
        unsafe { sb_stemmer_delete(ptr.as_ptr()) };
    }

    /// # Safety
    /// `handle` must be exclusively borrowed, and caller bounds `word.len()` by `MAX_STEMMED_BYTES`.
    pub unsafe fn stem<'a>(_index: c_int, handle: NonNull<Handle>, word: &str) -> Option<&'a str> {
        let size = c_int::try_from(word.len()).expect("caller bounds word by MAX_STEMMED_BYTES");
        // SAFETY: `handle` is exclusively borrowed and `word` is valid for `size` bytes.
        let out_ptr = unsafe { sb_stemmer_stem(handle.as_ptr(), word.as_ptr(), size) };
        if out_ptr.is_null() {
            return None;
        }
        // SAFETY: `sb_stemmer_stem` succeeded immediately before this call.
        let out_len = usize::try_from(unsafe { sb_stemmer_length(handle.as_ptr()) }).ok()?;
        // SAFETY: UTF-8 `libstemmer` returns valid UTF-8 alive until the next call on or deletion of `handle`.
        Some(unsafe {
            if out_len == 0 {
                ""
            } else {
                std::str::from_utf8_unchecked(slice::from_raw_parts(out_ptr, out_len))
            }
        })
    }
}

#[derive(Clone, Copy)]
enum CacheEntry {
    Empty,
    Unavailable,
    Live(NonNull<backend::Handle>),
}

struct StemmerCache([Cell<CacheEntry>; SNOWBALL_COUNT]);

impl Drop for StemmerCache {
    fn drop(&mut self) {
        for (index, slot) in (0..).zip(&mut self.0) {
            if let CacheEntry::Live(handle) = *slot.get_mut() {
                // SAFETY: Every `Live` slot owns a handle created for `index`, freed once at thread exit.
                unsafe { backend::delete(index, handle) };
            }
        }
    }
}

thread_local! {
    static CACHE: StemmerCache = const { StemmerCache([const { Cell::new(CacheEntry::Empty) }; SNOWBALL_COUNT]) };
}

pub struct Stemmer {
    env: NonNull<backend::Handle>,
    slot: usize,
    index: c_int,
}

impl Stemmer {
    pub fn checkout(algorithm: Algorithm) -> Option<Self> {
        debug_assert!(algorithm.is_snowball());
        let raw = algorithm as i8;
        let index = c_int::from(raw);
        // SAFETY: Callers only pass Snowball algorithms, whose discriminants span `0..SNOWBALL_COUNT`.
        let slot = unsafe { usize::try_from(raw).unwrap_unchecked() };

        let cached = CACHE.with(|cache| {
            // SAFETY: `slot < SNOWBALL_COUNT` by the `Algorithm` discriminant layout asserted above.
            unsafe { cache.0.get_unchecked(slot) }.replace(CacheEntry::Empty)
        });

        let env = match cached {
            CacheEntry::Live(ptr) => ptr,
            CacheEntry::Unavailable => {
                CACHE.with(|cache| {
                    // SAFETY: `slot < SNOWBALL_COUNT`.
                    unsafe { cache.0.get_unchecked(slot) }.set(CacheEntry::Unavailable);
                });
                return None;
            }
            CacheEntry::Empty => {
                if let Some(ptr) = backend::new(slot, index) {
                    ptr
                } else {
                    CACHE.with(|cache| {
                        // SAFETY: `slot < SNOWBALL_COUNT`.
                        unsafe { cache.0.get_unchecked(slot) }.set(CacheEntry::Unavailable);
                    });
                    return None;
                }
            }
        };

        Some(Self { env, slot, index })
    }

    /// `None` if the stemmer failed, which leaves the word as it is.
    pub fn stem(&mut self, word: &str) -> Option<&str> {
        // SAFETY: `self.env` is exclusively borrowed via `&mut self` for this `self.index`.
        unsafe { backend::stem(self.index, self.env, word) }
    }
}

impl Drop for Stemmer {
    fn drop(&mut self) {
        let env = self.env;
        let returned = CACHE
            .try_with(|cache| {
                // SAFETY: `self.slot < SNOWBALL_COUNT` was established in `checkout`.
                let cell = unsafe { cache.0.get_unchecked(self.slot) };
                if matches!(cell.get(), CacheEntry::Empty) {
                    cell.set(CacheEntry::Live(env));
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);

        if !returned {
            // SAFETY: `env` is exclusively owned for `self.index` and was not returned to TLS.
            unsafe { backend::delete(self.index, env) };
        }
    }
}

const fn serbian_digraph(c: char) -> Option<(char, char)> {
    match c {
        'Љ' | 'љ' => Some(('l', 'j')),
        'Њ' | 'њ' => Some(('n', 'j')),
        'Џ' | 'џ' => Some(('d', 'ž')),
        _ => None,
    }
}

/// Copies the capitals of `original` onto `stemmed`, character by character. `lowercased` is what was stemmed.
fn restore_case(stemmed: &str, original: &str, lowercased: &str, algorithm: Algorithm) -> String {
    let mut original = original.chars();

    // Stemmers that drop a prefix (Indonesian, Dutch) leave the stem further into the word. Irish is aligned below.
    // shortcut: a stem that also changes letters isn't found, and takes capitals from the start of the word.
    if algorithm != Algorithm::Irish
        && let Some(at) = lowercased.find(stemmed)
    {
        original.by_ref().take(lowercased[..at].chars().count()).for_each(drop);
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
            Some('İ') if c == 'i' => restored.push('İ'),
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

/// Splits an elided word from the word it is attached to, which the stemmer would keep together: `l'amico` is
/// `l` and `amico`.
fn split_elision(word: &str, algorithm: Algorithm) -> Option<(&str, &str)> {
    let elided: &[&str] = match algorithm {
        Algorithm::Italian => &[
            "agl", "alcun", "all", "anch", "bell", "buon", "c", "ciascun", "coll", "com", "cos", "d", "dagl", "dall",
            "degl", "dell", "dev", "dov", "gl", "grand", "l", "m", "mezz", "negl", "nell", "nessun", "nient", "pell",
            "qualcun", "quand", "quell", "quest", "s", "sant", "senz", "sugl", "sull", "t", "tutt", "un", "v",
        ],
        Algorithm::Catalan => &["d", "l", "m", "n", "s", "t"],
        Algorithm::French => &[
            "c", "d", "j", "l", "m", "n", "qu", "s", "t", "z", "jusqu", "lorsqu", "puisqu", "quoiqu",
        ],
        Algorithm::Portuguese => &["d"],
        Algorithm::Yiddish => &["כ", "מ", "ס"],
        _ => return None,
    };

    word.split_once('\'')
        .filter(|(prefix, rest)| !rest.is_empty() && elided.iter().any(|e| e.eq_ignore_ascii_case(prefix)))
}

/// Joins Catalan `l•l` into one word like `l·l`, and turns the single quotes U+201A and U+201B into U+2019, which
/// UAX #29 keeps inside words. Each replacement has the same UTF-8 length, so byte offsets carry over.
fn segment_text(text: &str, algorithm: Algorithm) -> Cow<'_, str> {
    let catalan = algorithm == Algorithm::Catalan && text.contains('•');
    if !catalan && !text.contains(['\u{201A}', '\u{201B}']) {
        return Cow::Borrowed(text);
    }

    let mut out = String::with_capacity(text.len());
    let mut previous = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\u{201A}' | '\u{201B}' => '\u{2019}',
            // U+2027 is a word-internal point like U+00B7, and as long as the bullet.
            '•' if catalan && matches!(previous, Some('l' | 'L')) && matches!(chars.peek(), Some('l' | 'L')) => {
                '\u{2027}'
            }
            _ => c,
        });
        previous = Some(c);
    }

    Cow::Owned(out)
}

/// Stems `lowercased`, the lowercased `bare`, into token text, with the capitals of `bare` if `case_sensitive`.
fn stem_text(
    env: &mut Stemmer,
    bare: &str,
    lowercased: &mut String,
    algorithm: Algorithm,
    case_sensitive: bool,
) -> String {
    // Some stemmers strip a whole word (Nepali `छ`, Porter `s`), which then stays as it is.
    let stemmed = (lowercased.len() <= MAX_STEMMED_BYTES)
        .then(|| env.stem(lowercased))
        .flatten()
        .map(|stemmed| {
            if algorithm == Algorithm::Esperanto {
                stemmed
            } else {
                stemmed.trim_end_matches('\'')
            }
        })
        .filter(|stemmed| !stemmed.is_empty());

    match stemmed {
        Some(stemmed) if case_sensitive => restore_case(stemmed, bare, lowercased, algorithm),
        Some(stemmed) => {
            if stemmed != lowercased.as_str() {
                lowercased.clear();
                lowercased.push_str(stemmed);
            }
            std::mem::take(lowercased)
        }
        None if case_sensitive => bare.to_owned(),
        None => std::mem::take(lowercased),
    }
}

/// Whether `word` is `st` and an ending, which an Esperanto apostrophe in front of it shortens from `estas`.
fn is_stas_elision(word: &str) -> bool {
    word.get(..2).is_some_and(|st| st.eq_ignore_ascii_case("st"))
        && ["as", "i", "is", "os", "u", "us"]
            .iter()
            .any(|ending| ending.eq_ignore_ascii_case(&word[2..]))
}

/// Whether `word` is the Irish `h`, `n` or `t` mutation of the vowel-initial word after it, as in `n-athair`.
/// The capitalized spelling `nAthair` stems the prefix away, so the hyphenated one drops it too.
fn is_irish_prefix(word: &str, following: &str) -> bool {
    let mut following = following.chars();

    matches!(word, "h" | "n" | "t" | "H" | "N" | "T")
        && following.next().map(normalize_punctuation) == Some('-')
        && following.next().is_some_and(|c| "aeiouáéíóúAEIOUÁÉÍÓÚ".contains(c))
}

/// Longer words are kept unstemmed.
// shortcut: some stemmers take quadratic time in the word length, no real word comes close to this.
pub(crate) const MAX_STEMMED_BYTES: usize = 1000;

#[allow(clippy::too_many_lines)]
pub fn tokenize(text: &str, algorithm: Algorithm, case_sensitive: bool) -> Result<Vec<Token>, Error> {
    let Some(mut env) = Stemmer::checkout(algorithm) else {
        return Err(Error::NoTokenizer(algorithm));
    };

    if text.is_empty() {
        return Ok(Vec::new());
    }

    // Compatibility forms are folded before segmenting, so `CO₂` and `m²` are one word like `CO2` and `m2`. Tokens
    // are positioned in the normalized text, and moved onto the original one at the end.
    let source = Normalized::new(text, true);
    let text: &str = &source.text;
    let segment_text = segment_text(text, algorithm);
    let mut char_offset = char_offsets(text);
    let mut tokens = Vec::new();
    let mut normalized = String::new();
    let mut lowercased = String::new();
    // Esperanto: whether a single quote is open, and where the previous word ended.
    let (mut quote_open, mut previous_end) = (false, 0);

    for (byte_start, segmented_word) in segment_text.unicode_word_indices() {
        let word = &text[byte_start..byte_start + segmented_word.len()];
        if algorithm == Algorithm::Esperanto {
            quote_open &= !text[previous_end..byte_start].contains(['.', '!', '?', '\n']);
            previous_end = byte_start + word.len();
        }
        let is_apostrophe = |c| normalize_punctuation(c) == '\'';
        let unprefixed = word.trim_start_matches(is_apostrophe);
        let trimmed = unprefixed.trim_end_matches(is_apostrophe);

        if algorithm == Algorithm::Irish && is_irish_prefix(word, &text[byte_start + word.len()..]) {
            continue;
        }

        // Soft hyphens, joiners and stress marks don't change which word it is.
        normalized.clear();
        normalized.reserve(trimmed.len());
        let mut same_len_per_char = true;
        for c in trimmed.chars() {
            match c {
                // The punt volat of `l·l`, as `segment_text` joined it or as a hyphenation point.
                '\u{2022}' | '\u{2027}' if algorithm == Algorithm::Catalan => normalized.push('·'),
                '\u{AD}' | '\u{200D}' | '\u{2060}' | '\u{FEFF}' => same_len_per_char = false,
                // Persian's stemmer needs ZWNJ (`nim-faseleh`) to tell verbal prefixes apart, then strips it itself.
                '\u{200C}' if algorithm != Algorithm::Persian => same_len_per_char = false,
                // Russian and Ukrainian stress marks. A grave one composes with `е` and `и`.
                '\u{300}' | '\u{301}' if matches!(algorithm, Algorithm::Russian | Algorithm::Ukrainian) => {
                    same_len_per_char = false;
                }
                '\u{400}' if matches!(algorithm, Algorithm::Russian | Algorithm::Ukrainian) => normalized.push('Е'),
                '\u{450}' if matches!(algorithm, Algorithm::Russian | Algorithm::Ukrainian) => normalized.push('е'),
                '\u{40D}' if matches!(algorithm, Algorithm::Russian | Algorithm::Ukrainian) => normalized.push('И'),
                '\u{45D}' if matches!(algorithm, Algorithm::Russian | Algorithm::Ukrainian) => normalized.push('и'),
                // Armenian emphasis, exclamation and question marks are written inside words.
                '\u{55B}' | '\u{55C}' | '\u{55E}' if algorithm == Algorithm::Armenian => same_len_per_char = false,
                // Vowel marks, kashida and the dagger alef are optional, and only some stemmers strip them.
                '\u{64B}'..='\u{652}' | '\u{640}' if algorithm == Algorithm::Persian => same_len_per_char = false,
                '\u{670}' if matches!(algorithm, Algorithm::Arabic | Algorithm::Persian) => same_len_per_char = false,
                // Yiddish digraphs aren't decomposed by NFKC, and the stemmer expects paired letters before vowels.
                '\u{5F0}' if algorithm == Algorithm::Yiddish => {
                    normalized.push_str("וו");
                    same_len_per_char = false;
                }
                '\u{5F1}' if algorithm == Algorithm::Yiddish => {
                    normalized.push_str("וי");
                    same_len_per_char = false;
                }
                '\u{5F2}' if algorithm == Algorithm::Yiddish => {
                    normalized.push_str("יי");
                    same_len_per_char = false;
                }
                _ => normalized.push(normalize_punctuation(c)),
            }
        }

        if !normalized.chars().any(char::is_alphanumeric) {
            continue;
        }

        let trimmed_start = byte_start + (word.len() - unprefixed.len());

        // Italian writes `È` as `E'` where the accented capital is hard to type, and `e` alone means "and".
        if algorithm == Algorithm::Italian
            && matches!(normalized.as_str(), "e" | "E")
            && text[trimmed_start + trimmed.len()..].starts_with(is_apostrophe)
        {
            let accented = if normalized == "E" { "È" } else { "è" };
            normalized.clear();
            normalized.push_str(accented);
        }

        // Compute character offsets safely
        let start = char_offset(trimmed_start);
        let len = trimmed.chars().count();
        let one_to_one = same_len_per_char && normalized.chars().count() == len;

        // Esperanto apostrophes that the segmenter leaves out of the word are elisions, unless they quote a phrase:
        // an apostrophe with no letter before it opens a quote, which the next closing one ends (or a sentence end).
        let (mut elided_start, mut elided_end) = (false, false);
        if algorithm == Algorithm::Esperanto {
            let before = &text[..trimmed_start];
            let opens = before
                .strip_suffix(is_apostrophe)
                .is_some_and(|rest| !rest.ends_with(char::is_alphanumeric));
            let closes = text[trimmed_start + trimmed.len()..].starts_with(is_apostrophe);
            if opens && closes && is_stas_elision(trimmed) {
                quote_open = false;
            } else {
                elided_start = opens && is_stas_elision(trimmed);
                quote_open |= opens && !elided_start;

                if closes {
                    elided_end = !quote_open;
                    quote_open = false;
                }
            }
        }

        // Compatibility ligatures such as `ﷺ` normalize into several words.
        let mut min_start = start;
        let word_end = start + len as u32;
        for mut part in normalized.unicode_words() {
            let (mut part_start, mut part_len) = if one_to_one {
                // `part` is a slice of `normalized`, so the pointer difference is its byte offset.
                let offset = part.as_ptr() as usize - normalized.as_ptr() as usize;
                (
                    start + normalized[..offset].chars().count() as u32,
                    part.chars().count() as u32,
                )
            } else {
                (min_start, word_end - min_start)
            };

            // Esperanto shortens `la` to `l'`, with or without a space after the apostrophe.
            if algorithm == Algorithm::Esperanto
                && let Some(rest) = part.strip_prefix("l'").or_else(|| part.strip_prefix("L'"))
                && !rest.is_empty()
            {
                // The `l` may be followed by ignorable characters in the original: `l\u{ad}'`.
                let before = if one_to_one {
                    1
                } else {
                    trimmed
                        .chars()
                        .skip((part_start - start) as usize)
                        .position(is_apostrophe)
                        .unwrap_or(1) as u32
                }
                .min(part_len.saturating_sub(1).max(1));
                tokens.push(Token {
                    text: if case_sensitive && part.starts_with('L') {
                        if !rest.chars().any(char::is_lowercase) && rest.chars().any(char::is_uppercase) {
                            "LA"
                        } else {
                            "La"
                        }
                    } else {
                        "la"
                    }
                    .to_owned(),
                    start: part_start,
                    len: before,
                });
                if part_len > before + 1 {
                    part_start += before + 1;
                    part_len -= before + 1;
                    min_start = min_start.max(part_start);
                }
                part = rest;
            }

            // The elided word is a token of its own: `jusqu'à` must not match a bare `à`.
            if let Some((prefix, rest)) = split_elision(part, algorithm) {
                let prefix_len = prefix.chars().count() as u32;
                lowercase_into(prefix, algorithm, &mut lowercased);
                tokens.push(Token {
                    text: stem_text(&mut env, prefix, &mut lowercased, algorithm, case_sensitive),
                    start: part_start,
                    len: if one_to_one { prefix_len } else { part_len },
                });
                if one_to_one {
                    part_start += prefix_len + 1;
                    part_len -= prefix_len + 1;
                }
                part = rest;
            }

            // The stemmer restores an elided Esperanto vowel from its apostrophe (`famili'`, `'stas`).
            let elided: String;
            let mut bare = part;
            let elided_all_caps = algorithm == Algorithm::Esperanto
                && elided_end
                && normalized.ends_with(part)
                && !part.chars().any(char::is_lowercase)
                && part.chars().filter(|c| c.is_uppercase()).count() >= 2;
            if elided_end && normalized.ends_with(part) {
                elided = format!("{bare}'");
                bare = &elided;
            } else if elided_start && normalized.starts_with(part) {
                // The restored `e` takes the case of the word, and the letter after it stays in line with the rest.
                let shout = !part.chars().any(char::is_lowercase);
                let (head, tail) = part.split_at(1);
                elided = format!(
                    "{}{}{tail}",
                    if part.starts_with(char::is_uppercase) { 'E' } else { 'e' },
                    if shout { head.to_owned() } else { head.to_lowercase() }
                );
                bare = &elided;
            }
            if algorithm == Algorithm::Esperanto
                && matches!(trimmed, "l" | "L")
                && text[trimmed_start + trimmed.len()..].starts_with(is_apostrophe)
            {
                lowercased.clear();
                lowercased.push_str("la");
            } else {
                lowercase_into(bare, algorithm, &mut lowercased);
            }

            let mut token_text = stem_text(&mut env, bare, &mut lowercased, algorithm, case_sensitive);
            if case_sensitive && elided_all_caps {
                token_text = token_text.to_uppercase();
            }

            tokens.push(Token {
                text: token_text,
                start: part_start,
                len: part_len,
            });
        }
    }

    source.remap(&mut tokens);
    Ok(tokens)
}

/// Freestanding libc allocation and memory shims for compiling Snowball C runtime on `wasm32-unknown-unknown`.
#[cfg(all(not(system_snowball), target_arch = "wasm32", target_os = "unknown"))]
mod wasm_libc_shim {
    use std::alloc::{Layout, alloc, dealloc, realloc};
    use std::ffi::c_int;
    use std::ptr;
    use std::slice;

    const WASM_ALLOC_ALIGN: usize = 16;

    /// # Safety
    /// Follows C `malloc`: returns null on allocation failure or a pointer aligned to `WASM_ALLOC_ALIGN`.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lt_wasm_malloc(size: usize) -> *mut u8 {
        let Some(total) = WASM_ALLOC_ALIGN.checked_add(size) else {
            return ptr::null_mut();
        };
        let Ok(layout) = Layout::from_size_align(total, WASM_ALLOC_ALIGN) else {
            return ptr::null_mut();
        };
        // SAFETY: `total >= WASM_ALLOC_ALIGN > 0` and `WASM_ALLOC_ALIGN` is a power of two.
        let base = unsafe { alloc(layout) };
        if base.is_null() {
            return ptr::null_mut();
        }
        // SAFETY: `base` points to at least `WASM_ALLOC_ALIGN` writable bytes aligned to 16 >= align_of::<usize>().
        unsafe {
            base.cast::<usize>().write(size);
            base.add(WASM_ALLOC_ALIGN)
        }
    }

    /// # Safety
    /// `ptr` must be null or previously returned by `lt_wasm_malloc` / `lt_wasm_realloc` and not yet freed.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lt_wasm_free(ptr: *mut u8) {
        if ptr.is_null() {
            return;
        }
        // SAFETY: Valid `lt_wasm_*` pointers sit `WASM_ALLOC_ALIGN` bytes after the header storing `old_size`.
        unsafe {
            let base = ptr.sub(WASM_ALLOC_ALIGN);
            let old_size = base.cast::<usize>().read();
            let layout = Layout::from_size_align_unchecked(WASM_ALLOC_ALIGN + old_size, WASM_ALLOC_ALIGN);
            dealloc(base, layout);
        }
    }

    /// # Safety
    /// `ptr` must be null or previously returned by `lt_wasm_malloc` / `lt_wasm_realloc` and not yet freed.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lt_wasm_realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
        if ptr.is_null() {
            // SAFETY: Equivalent to `lt_wasm_malloc`.
            return unsafe { lt_wasm_malloc(new_size) };
        }
        if new_size == 0 {
            // SAFETY: `ptr` is non-null and owned by this allocator.
            unsafe { lt_wasm_free(ptr) };
            return ptr::null_mut();
        }
        let Some(new_total) = WASM_ALLOC_ALIGN.checked_add(new_size) else {
            return ptr::null_mut();
        };
        if Layout::from_size_align(new_total, WASM_ALLOC_ALIGN).is_err() {
            return ptr::null_mut();
        }
        // SAFETY: `ptr` was allocated with a `WASM_ALLOC_ALIGN` header holding `old_size`.
        unsafe {
            let base = ptr.sub(WASM_ALLOC_ALIGN);
            let old_size = base.cast::<usize>().read();
            let old_layout = Layout::from_size_align_unchecked(WASM_ALLOC_ALIGN + old_size, WASM_ALLOC_ALIGN);
            let new_base = realloc(base, old_layout, new_total);
            if new_base.is_null() {
                return ptr::null_mut();
            }
            new_base.cast::<usize>().write(new_size);
            new_base.add(WASM_ALLOC_ALIGN)
        }
    }

    /// # Safety
    /// `lhs` and `rhs` must each be valid for reads of `count` bytes when `count > 0`.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn lt_wasm_memcmp(lhs: *const u8, rhs: *const u8, count: usize) -> c_int {
        if count == 0 {
            return 0;
        }
        // SAFETY: Caller guarantees `lhs` and `rhs` are valid for `count` bytes.
        let (a, b) = unsafe { (slice::from_raw_parts(lhs, count), slice::from_raw_parts(rhs, count)) };
        match a.cmp(b) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }

    /// # Safety
    /// `dst` and `src` must be valid for non-overlapping writes/reads of `count` bytes when `count > 0`.
    #[unsafe(no_mangle)]
    pub const unsafe extern "C" fn lt_wasm_memcpy(dst: *mut u8, src: *const u8, count: usize) -> *mut u8 {
        if count > 0 {
            // SAFETY: Caller guarantees non-overlapping valid ranges of `count` bytes.
            unsafe { ptr::copy_nonoverlapping(src, dst, count) };
        }
        dst
    }

    /// # Safety
    /// `dst` and `src` must be valid for writes/reads of `count` bytes when `count > 0`.
    #[unsafe(no_mangle)]
    pub const unsafe extern "C" fn lt_wasm_memmove(dst: *mut u8, src: *const u8, count: usize) -> *mut u8 {
        if count > 0 {
            // SAFETY: Caller guarantees valid ranges of `count` bytes (overlap allowed).
            unsafe { ptr::copy(src, dst, count) };
        }
        dst
    }

    /// # Safety
    /// `dst` must be valid for writes of `count` bytes when `count > 0`.
    #[unsafe(no_mangle)]
    pub const unsafe extern "C" fn lt_wasm_memset(dst: *mut u8, value: c_int, count: usize) -> *mut u8 {
        if count > 0 {
            // SAFETY: Caller guarantees `dst` is valid for `count` bytes.
            unsafe { ptr::write_bytes(dst, value as u8, count) };
        }
        dst
    }
}
