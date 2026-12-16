//! Split Chinese, Japanese, Korean and Southeast Asian text into words, with Lindera or ICU.
//! [`set_dictionary_path`](crate::set_dictionary_path), `set_dictionary_bundle` and
//! `set_japanese_embedded_dictionary` choose the Lindera dictionary. Call them before the first
//! [`tokenize`](crate::tokenize) of that language.
//!
//! ```
//! # #[cfg(feature = "southeast-asian")]
//! # {
//! use language_tokenizer::{Algorithm, tokenize};
//!
//! assert!(tokenize("ภาษาไทย", Algorithm::Thai, false).unwrap().len() > 1);
//! # }
//! ```

#[cfg(icu_backend)]
use icu_segmenter::{WordSegmenter, WordSegmenterBorrowed, options::WordBreakInvariantOptions};
#[cfg(all(lindera_backend, feature = "lindera-bundle"))]
use lindera::dictionary::{
    Dictionary, Metadata,
    core::{
        character_definition::CharacterDefinition, connection_cost_matrix::ConnectionCostMatrix,
        prefix_dictionary::PrefixDictionary, unknown_dictionary::UnknownDictionary,
    },
};
#[cfg(lindera_backend)]
use lindera::{
    analysis::tokenizer::Tokenizer,
    dictionary::{load_dictionary, load_fs_dictionary},
    mode::Mode,
    segmenter::Segmenter,
};
#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
use std::borrow::Cow;
#[cfg(all(lindera_backend, feature = "lindera-bundle"))]
use std::io::{Cursor, Read as _};
#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
use std::ops::Range;
#[cfg(all(lindera_backend, feature = "lindera-bundle"))]
use std::sync::Arc;
#[cfg(icu_backend)]
use std::sync::LazyLock;
#[cfg(lindera_backend)]
use std::{
    path::PathBuf,
    sync::{Mutex, OnceLock, PoisonError},
};
#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
use unicode_normalization::{UnicodeNormalization, is_nfc, is_nfkc};
#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
use unicode_segmentation::UnicodeSegmentation;

#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
use crate::char_offsets;
#[cfg(any(lindera_backend, icu_backend))]
use crate::normalize_punctuation;
#[cfg(feature = "japanese-lindera")]
use crate::types::JapaneseDictionaryKind;
use crate::types::{Algorithm, Error, Token};

#[cfg(lindera_backend)]
enum DictionarySource {
    Path(PathBuf),
    #[cfg(feature = "lindera-bundle")]
    Loaded(Dictionary),
}

/// Defines a CJK Lindera tokenizer: a lazily-built [`Tokenizer`] shared by all threads, which loads
/// its dictionary from the path or bundle set via [`set_dictionary_path`] / `set_dictionary_bundle`,
/// falling back to `$embedded_uri` (an `embedded://...` Lindera URI) if nothing was set.
#[cfg(lindera_backend)]
macro_rules! lindera_language {
    ($module:ident, $algorithm:expr, $embedded_uri:expr) => {
        mod $module {
            use super::{
                Algorithm, DictionarySource, Error, Mode, Mutex, OnceLock, PoisonError, Segmenter, Tokenizer,
                load_dictionary, load_fs_dictionary,
            };

            /// The configured dictionary source. Also held while loading, so the dictionary loads once, and
            /// settings can't change meanwhile.
            static DICTIONARY_SOURCE: Mutex<Option<DictionarySource>> = Mutex::new(None);
            static TOKENIZER: OnceLock<Tokenizer> = OnceLock::new();

            #[cfg(feature = "lindera-bundle")]
            pub fn is_loaded() -> bool {
                TOKENIZER.get().is_some()
            }

            /// Runs `set` only if the tokenizer isn't built yet, returns `false` otherwise.
            pub fn configure(set: impl FnOnce(&mut Option<DictionarySource>)) -> bool {
                let mut source = DICTIONARY_SOURCE.lock().unwrap_or_else(PoisonError::into_inner);

                if TOKENIZER.get().is_some() {
                    return false;
                }

                set(&mut source);
                true
            }

            /// Returns this language's tokenizer, building it on first use.
            pub fn tokenizer() -> Result<&'static Tokenizer, Error> {
                if let Some(tokenizer) = TOKENIZER.get() {
                    return Ok(tokenizer);
                }

                let mut source = DICTIONARY_SOURCE.lock().unwrap_or_else(PoisonError::into_inner);

                if let Some(tokenizer) = TOKENIZER.get() {
                    return Ok(tokenizer);
                }

                let dictionary = match source.as_ref() {
                    Some(DictionarySource::Path(path)) => load_fs_dictionary(path).map_err(|error| error.to_string()),
                    #[cfg(feature = "lindera-bundle")]
                    Some(DictionarySource::Loaded(dict)) => Ok(dict.clone()),
                    None => load_dictionary($embedded_uri).map_err(|error| {
                        format!("no dictionary path is set, and loading the embedded dictionary failed: {error}")
                    }),
                }
                .map_err(|cause| Error::NoDictionary($algorithm, cause))?;

                let tokenizer =
                    TOKENIZER.get_or_init(|| Tokenizer::new(Segmenter::new(Mode::Normal, dictionary, None)));
                *source = None;
                Ok(tokenizer)
            }
        }
    };
}

#[cfg(feature = "japanese-lindera")]
static JAPANESE_EMBEDDED_KIND: Mutex<Option<JapaneseDictionaryKind>> = Mutex::new(None);

/// Selects which embedded Japanese dictionary [`crate::tokenize`] falls back to when no path is set via [`set_dictionary_path`].
///
/// Selecting a `kind` whose `japanese-lindera-embed-*` feature wasn't compiled in makes that fallback fail with
/// [`Error::NoDictionary`].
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
    let kind = selected.unwrap_or(if cfg!(feature = "japanese-lindera-embed-ipadic-neologd") {
        JapaneseDictionaryKind::IpadicNeologd
    } else if cfg!(feature = "japanese-lindera-embed-unidic") {
        JapaneseDictionaryKind::Unidic
    } else {
        JapaneseDictionaryKind::Ipadic
    });

    match kind {
        JapaneseDictionaryKind::Ipadic => "embedded://ipadic",
        JapaneseDictionaryKind::IpadicNeologd => "embedded://ipadic-neologd",
        JapaneseDictionaryKind::Unidic => "embedded://unidic",
    }
}

#[cfg(feature = "japanese-lindera")]
lindera_language!(japanese, Algorithm::Japanese, super::japanese_embedded_uri());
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
/// [`crate::tokenize`] call), so a wrong path can be corrected. Returns `true` if `path` was applied.
#[cfg(lindera_backend)]
pub fn set_dictionary_path(algorithm: Algorithm, path: Option<PathBuf>) -> bool {
    let source = path.map(DictionarySource::Path);
    match algorithm {
        #[cfg(feature = "japanese-lindera")]
        Algorithm::Japanese => japanese::configure(|current| *current = source),
        #[cfg(feature = "chinese-lindera")]
        Algorithm::Chinese => chinese::configure(|current| *current = source),
        #[cfg(feature = "korean-lindera")]
        Algorithm::Korean => korean::configure(|current| *current = source),
        _ => false,
    }
}

/// The most a dictionary bundle may unpack to, which is well above the largest dictionary and stops a zip bomb.
#[cfg(all(lindera_backend, feature = "lindera-bundle"))]
const MAX_BUNDLE_BYTES: u64 = 2 << 30;

#[cfg(all(lindera_backend, feature = "lindera-bundle"))]
fn load_dictionary_bundle(algorithm: Algorithm, bytes: &[u8]) -> Result<Dictionary, Error> {
    let err = |msg: String| Error::NoDictionary(algorithm, msg);
    let mut archive =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| err(format!("invalid dictionary zip archive: {e}")))?;

    let mut metadata = None;
    let mut char_def = None;
    let mut unk = None;
    let mut matrix = None;
    let mut dict_trie = None;
    let mut dict_valsidx = None;
    let mut dict_vals = None;
    let mut dict_wordsidx = None;
    let mut dict_words = None;
    let mut budget = MAX_BUNDLE_BYTES;

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|e| err(format!("failed to read zip entry {index}: {e}")))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .name()
            .map_err(|e| err(format!("invalid zip entry name at {index}: {e}")))?
            .into_owned();
        if name.starts_with("__MACOSX/") {
            continue;
        }
        let file_name = name.rsplit(['/', '\\']).next().unwrap_or(&name);
        let slot = match file_name {
            "metadata.json" => &mut metadata,
            "char_def.bin" => &mut char_def,
            "unk.bin" => &mut unk,
            "matrix.mtx" => &mut matrix,
            "dict.trie" => &mut dict_trie,
            "dict.valsidx" => &mut dict_valsidx,
            "dict.vals" => &mut dict_vals,
            "dict.wordsidx" => &mut dict_wordsidx,
            "dict.words" => &mut dict_words,
            _ => continue,
        };
        if slot.is_some() {
            return Err(err(format!("duplicate `{file_name}` in dictionary bundle")));
        }
        let cap = usize::try_from(entry.size()).unwrap_or(0).min(16 * 1024 * 1024);
        let mut buf = Vec::with_capacity(cap);
        // One byte past the budget tells an entry that is too large from one that just fits. The declared size is not
        // trusted.
        (&mut entry)
            .take(budget + 1)
            .read_to_end(&mut buf)
            .map_err(|e| err(format!("failed to decompress `{file_name}`: {e}")))?;
        budget = budget.checked_sub(buf.len() as u64).ok_or_else(|| {
            err(format!(
                "dictionary bundle unpacks to more than {MAX_BUNDLE_BYTES} bytes"
            ))
        })?;
        *slot = Some(buf);
    }

    let take =
        |slot: Option<Vec<u8>>, name: &str| slot.ok_or_else(|| err(format!("missing `{name}` in dictionary bundle")));
    let metadata_bytes = take(metadata, "metadata.json")?;
    let char_def_bytes = take(char_def, "char_def.bin")?;
    let unk_bytes = take(unk, "unk.bin")?;
    let matrix_bytes = take(matrix, "matrix.mtx")?;
    let dict_trie_bytes = take(dict_trie, "dict.trie")?;
    let dict_valsidx_bytes = take(dict_valsidx, "dict.valsidx")?;
    let dict_vals_bytes = take(dict_vals, "dict.vals")?;
    let dict_wordsidx_bytes = take(dict_wordsidx, "dict.wordsidx")?;
    let dict_words_bytes = take(dict_words, "dict.words")?;

    let metadata = Metadata::load(&metadata_bytes).map_err(|e| err(e.to_string()))?;
    let character_definition = CharacterDefinition::load(&char_def_bytes).map_err(|e| err(e.to_string()))?;
    let unknown_dictionary = UnknownDictionary::load(&unk_bytes).map_err(|e| err(e.to_string()))?;
    let connection_cost_matrix = ConnectionCostMatrix::load(matrix_bytes).map_err(|e| err(e.to_string()))?;
    let prefix_dictionary = PrefixDictionary::load(
        dict_trie_bytes,
        dict_valsidx_bytes,
        dict_vals_bytes,
        dict_wordsidx_bytes,
        dict_words_bytes,
    )
    .map_err(|e| err(e.to_string()))?;

    Ok(Dictionary {
        prefix_dictionary: Arc::new(prefix_dictionary),
        connection_cost_matrix: Arc::new(connection_cost_matrix),
        character_definition: Arc::new(character_definition),
        unknown_dictionary: Arc::new(unknown_dictionary),
        metadata: Arc::new(metadata),
    })
}

/// Sets or clears (`bundle == None`) a zipped Lindera dictionary bundle for `algorithm` in memory.
///
/// Accepts the bytes of a `.zip` archive containing a Lindera-built dictionary (`metadata.json`, `char_def.bin`,
/// `unk.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`, `dict.words`), either at the
/// archive root or inside a subdirectory (such as official Lindera release archives).
///
/// The last call wins until that language's dictionary is loaded (by its first successful [`crate::tokenize`] call).
/// Returns `Ok(true)` if applied, or `Ok(false)` if `algorithm` has no Lindera backend or its dictionary is already
/// loaded.
///
/// # Errors
/// Returns [`Error::NoDictionary`] if `bundle` is not a valid Lindera dictionary zip archive.
#[cfg(all(lindera_backend, feature = "lindera-bundle"))]
pub fn set_dictionary_bundle(algorithm: Algorithm, bundle: Option<&[u8]>) -> Result<bool, Error> {
    let loaded = match algorithm {
        #[cfg(feature = "japanese-lindera")]
        Algorithm::Japanese if !japanese::is_loaded() => true,
        #[cfg(feature = "chinese-lindera")]
        Algorithm::Chinese if !chinese::is_loaded() => true,
        #[cfg(feature = "korean-lindera")]
        Algorithm::Korean if !korean::is_loaded() => true,
        _ => false,
    };
    if !loaded {
        return Ok(false);
    }

    let source = bundle
        .map(|bytes| load_dictionary_bundle(algorithm, bytes).map(DictionarySource::Loaded))
        .transpose()?;

    Ok(match algorithm {
        #[cfg(feature = "japanese-lindera")]
        Algorithm::Japanese => japanese::configure(|current| *current = source),
        #[cfg(feature = "chinese-lindera")]
        Algorithm::Chinese => chinese::configure(|current| *current = source),
        #[cfg(feature = "korean-lindera")]
        Algorithm::Korean => korean::configure(|current| *current = source),
        _ => false,
    })
}

/// Text normalized for a segmenter, able to map its byte ranges back onto the original.
#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
pub struct Normalized<'a> {
    original: &'a str,
    pub text: Cow<'a, str>,
    /// Byte offsets in `text` and `original` where each grapheme starts. Empty if `text` is the original.
    starts: Vec<(usize, usize)>,
}

#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
impl<'a> Normalized<'a> {
    /// `compatibility` selects NFKC, which folds full-width and half-width forms (for CJK). Otherwise NFC is used,
    /// since NFKC would split the Thai and Lao `am` vowel, which segmenters need in one piece, and only the width
    /// forms are folded.
    pub fn new(original: &'a str, compatibility: bool) -> Self {
        let unchanged = if compatibility {
            is_nfkc(original)
        } else {
            is_nfc(original) && !original.contains(['\u{E4D}', '\u{ECD}']) && !original.contains(is_width_form)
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

            if !compatibility && !grapheme.chars().any(is_width_form) {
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

    /// Moves `tokens`, positioned in chars of the normalized text with ascending starts, onto the original text.
    #[cfg(snowball_backend)]
    pub fn remap(&self, tokens: &mut [Token]) {
        if self.starts.is_empty() {
            return;
        }

        let char_bytes: Vec<usize> = self
            .text
            .char_indices()
            .map(|(at, _)| at)
            .chain([self.text.len()])
            .collect();
        let mut char_offset = char_offsets(self.original);

        for token in tokens {
            let start = token.start as usize;
            let source = self.source_range(char_bytes[start]..char_bytes[start + token.len as usize]);
            token.start = char_offset(source.start);
            token.len = self.original[source].chars().count() as u32;
        }
    }

    /// Builds tokens from ascending byte ranges of the normalized text, positioned in the original one.
    /// A segment's own text, if given, replaces the one in its range. Texts are lowercased if `lowercase`.
    #[cfg(any(lindera_backend, icu_backend))]
    fn tokens(&self, segments: impl Iterator<Item = (Range<usize>, Option<String>)>, lowercase: bool) -> Vec<Token> {
        let mut char_offset = char_offsets(self.original);

        segments
            .map(|(range, replacement)| {
                let source = self.source_range(range.clone());
                let mut text = replacement.unwrap_or_else(|| self.text[range].to_owned());
                if text.chars().any(|c| normalize_punctuation(c) != c) {
                    text = text.chars().map(normalize_punctuation).collect();
                }
                if lowercase
                    && text
                        .chars()
                        .any(|c| c.is_uppercase() || (!c.is_lowercase() && c.to_lowercase().ne([c])))
                {
                    text = crate::matcher::lowercase(&text, Algorithm::None);
                }

                Token {
                    text,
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
#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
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

/// Full-width and half-width forms, which NFC leaves as they are.
#[cfg(any(snowball_backend, lindera_backend, icu_backend))]
const fn is_width_form(c: char) -> bool {
    matches!(c, '\u{FF00}'..='\u{FFEF}')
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
fn lindera_tokens(
    text: &str,
    tokenizer: &Tokenizer,
    algorithm: Algorithm,
    case_sensitive: bool,
) -> Result<Vec<Token>, Error> {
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
        !case_sensitive,
    ))
}

/// Dispatches to whichever CJK tokenizer backend is compiled in for `algorithm`. Each match
/// arm is individually feature-gated, so a language with no backend enabled simply falls
/// through to the catch-all [`Error::NoTokenizer`].
pub fn tokenize_cjk(text: &str, algorithm: Algorithm, case_sensitive: bool) -> Result<Vec<Token>, Error> {
    match algorithm {
        #[cfg(feature = "chinese-lindera")]
        Algorithm::Chinese => lindera_tokens(text, chinese::tokenizer()?, algorithm, case_sensitive),
        #[cfg(all(feature = "chinese-icu", not(feature = "chinese-lindera")))]
        Algorithm::Chinese => Ok(tokenize_icu(text, true, case_sensitive)),

        #[cfg(feature = "japanese-lindera")]
        Algorithm::Japanese => lindera_tokens(text, japanese::tokenizer()?, algorithm, case_sensitive),
        #[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
        Algorithm::Japanese => Ok(tokenize_icu(text, true, case_sensitive)),

        #[cfg(feature = "korean-lindera")]
        Algorithm::Korean => lindera_tokens(text, korean::tokenizer()?, algorithm, case_sensitive),

        _ => Err(Error::NoTokenizer(algorithm)),
    }
}

/// Keeps only word-like segments (letters, numbers, ideographs), dropping spaces and punctuation.
/// See [`Normalized::new`] for `compatibility`.
#[cfg(icu_backend)]
pub fn tokenize_icu(text: &str, compatibility: bool, case_sensitive: bool) -> Vec<Token> {
    static SEGMENTER: LazyLock<WordSegmenterBorrowed<'static>> =
        LazyLock::new(|| WordSegmenter::new_dictionary(WordBreakInvariantOptions::default()));

    let normalized = Normalized::new(text, compatibility);
    let mut previous_end = 0;

    normalized.tokens(
        SEGMENTER
            .segment_str(&normalized.text)
            .iter_with_word_type()
            .filter_map(|(end, word_type)| {
                let start = std::mem::replace(&mut previous_end, end);

                // The segmenter counts underscores and the like as words.
                (word_type.is_word_like() && normalized.text[start..end].chars().any(char::is_alphanumeric))
                    .then_some((start..end, None))
            }),
        !case_sensitive,
    )
}
