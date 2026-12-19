//! Tokenize UTF-8 text and match token sequences.
//!
//! ```c
//! LtTokenList* words = NULL;
//! if (lt_tokenize("running", LT_NUL_TERMINATED, LT_ALGORITHM_ENGLISH, false, &words))
//!     lt_tokens_free(words);
//! ```

extern crate language_tokenizer_core as language_tokenizer;

use std::cell::RefCell;
use std::ffi::{CStr, c_char};
use std::ptr;
use std::slice;

use language_tokenizer::{Algorithm, Error, JapaneseDictionaryKind, MatchMode, MatchResult, Token, preview_for_error};

/// Sentinel byte length indicating that the caller passed a NUL-terminated C string.
///
/// cbindgen:ignore
pub const LT_NUL_TERMINATED: usize = usize::MAX;

/// Sentinel offset returned in [`LtMatchResult::offset`] when `lt_find_match` finds no match.
pub const LT_NO_MATCH: u32 = u32::MAX;

/// Total number of discriminants defined for [`LtAlgorithm`] (`LT_ALGORITHM_NONE = -1` through `LT_ALGORITHM_KHMER = 45`).
pub const LT_ALGORITHM_COUNT: usize = 47;

/// Language / tokenization algorithm identifier for the C ABI (`LT_ALGORITHM_NONE = -1` through `LT_ALGORITHM_KHMER = 45`).
pub type LtAlgorithm = i8;

pub const LT_ALGORITHM_NONE: LtAlgorithm = -1;
pub const LT_ALGORITHM_ARABIC: LtAlgorithm = 0;
pub const LT_ALGORITHM_ARMENIAN: LtAlgorithm = 1;
pub const LT_ALGORITHM_BASQUE: LtAlgorithm = 2;
pub const LT_ALGORITHM_CATALAN: LtAlgorithm = 3;
pub const LT_ALGORITHM_CZECH: LtAlgorithm = 4;
pub const LT_ALGORITHM_DANISH: LtAlgorithm = 5;
pub const LT_ALGORITHM_DUTCH: LtAlgorithm = 6;
pub const LT_ALGORITHM_DUTCH_PORTER: LtAlgorithm = 7;
pub const LT_ALGORITHM_EARLY_MODERN_ENGLISH: LtAlgorithm = 8;
pub const LT_ALGORITHM_ENGLISH: LtAlgorithm = 9;
pub const LT_ALGORITHM_ESPERANTO: LtAlgorithm = 10;
pub const LT_ALGORITHM_ESTONIAN: LtAlgorithm = 11;
pub const LT_ALGORITHM_FINNISH: LtAlgorithm = 12;
pub const LT_ALGORITHM_FRENCH: LtAlgorithm = 13;
pub const LT_ALGORITHM_GERMAN: LtAlgorithm = 14;
pub const LT_ALGORITHM_GREEK: LtAlgorithm = 15;
pub const LT_ALGORITHM_HINDI: LtAlgorithm = 16;
pub const LT_ALGORITHM_HUNGARIAN: LtAlgorithm = 17;
pub const LT_ALGORITHM_INDONESIAN: LtAlgorithm = 18;
pub const LT_ALGORITHM_IRISH: LtAlgorithm = 19;
pub const LT_ALGORITHM_ITALIAN: LtAlgorithm = 20;
pub const LT_ALGORITHM_LITHUANIAN: LtAlgorithm = 21;
pub const LT_ALGORITHM_LOVINS: LtAlgorithm = 22;
pub const LT_ALGORITHM_NEPALI: LtAlgorithm = 23;
pub const LT_ALGORITHM_NORWEGIAN: LtAlgorithm = 24;
pub const LT_ALGORITHM_PERSIAN: LtAlgorithm = 25;
pub const LT_ALGORITHM_POLISH: LtAlgorithm = 26;
pub const LT_ALGORITHM_PORTER: LtAlgorithm = 27;
pub const LT_ALGORITHM_PORTUGUESE: LtAlgorithm = 28;
pub const LT_ALGORITHM_ROMANIAN: LtAlgorithm = 29;
pub const LT_ALGORITHM_RUSSIAN: LtAlgorithm = 30;
pub const LT_ALGORITHM_SERBIAN: LtAlgorithm = 31;
pub const LT_ALGORITHM_SESOTHO: LtAlgorithm = 32;
pub const LT_ALGORITHM_SPANISH: LtAlgorithm = 33;
pub const LT_ALGORITHM_SWEDISH: LtAlgorithm = 34;
pub const LT_ALGORITHM_TAMIL: LtAlgorithm = 35;
pub const LT_ALGORITHM_TURKISH: LtAlgorithm = 36;
pub const LT_ALGORITHM_UKRAINIAN: LtAlgorithm = 37;
pub const LT_ALGORITHM_YIDDISH: LtAlgorithm = 38;
pub const LT_ALGORITHM_JAPANESE: LtAlgorithm = 39;
pub const LT_ALGORITHM_CHINESE: LtAlgorithm = 40;
pub const LT_ALGORITHM_KOREAN: LtAlgorithm = 41;
pub const LT_ALGORITHM_THAI: LtAlgorithm = 42;
pub const LT_ALGORITHM_BURMESE: LtAlgorithm = 43;
pub const LT_ALGORITHM_LAO: LtAlgorithm = 44;
pub const LT_ALGORITHM_KHMER: LtAlgorithm = 45;

/// Embedded Japanese dictionary kind for Lindera builds.
pub type LtJapaneseDictionaryKind = u8;

pub const LT_JAPANESE_DICTIONARY_KIND_IPADIC: LtJapaneseDictionaryKind = 0;
pub const LT_JAPANESE_DICTIONARY_KIND_IPADIC_NEOLOGD: LtJapaneseDictionaryKind = 1;
pub const LT_JAPANESE_DICTIONARY_KIND_UNIDIC: LtJapaneseDictionaryKind = 2;

/// How `lt_count` counts Chinese, Japanese and Korean words.
pub type LtCjkMode = u8;

/// Every Han character, hiragana and katakana is one word, like in Word and `LibreOffice`.
pub const LT_CJK_MODE_OFFICE: LtCjkMode = 0;
/// Words come from the dictionary or ICU backend of the algorithm.
pub const LT_CJK_MODE_DICTIONARY: LtCjkMode = 1;

/// Written by `lt_count`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct LtCounts {
    pub words: usize,
    /// Grapheme clusters, without line breaks.
    pub chars: usize,
    /// Grapheme clusters, without line breaks, spaces and zero-width separators.
    pub chars_no_spaces: usize,
    pub sentences: usize,
    pub paragraphs: usize,
}

/// Token matching strategy selector.
pub type LtMatchModeKind = u8;

pub const LT_MATCH_MODE_KIND_EXACT: LtMatchModeKind = 0;
pub const LT_MATCH_MODE_KIND_FUZZY: LtMatchModeKind = 1;
pub const LT_MATCH_MODE_KIND_BOTH: LtMatchModeKind = 2;

/// Configuration for `lt_find_match` and `lt_find_all_matches`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LtMatchMode {
    pub kind: LtMatchModeKind,
    /// Similarity threshold in `[0.0, 1.0]`; ignored when `kind == LT_MATCH_MODE_KIND_EXACT`.
    pub threshold: f64,
}

/// Whether a [`LtMatchResult`] was an exact or fuzzy match.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LtMatchKind {
    Exact = 0,
    Fuzzy = 1,
}

/// Error code recorded for the most recent failed FFI call on the calling thread.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LtErrorCode {
    Ok = 0,
    InvalidArgument = 1,
    InvalidUtf8 = 2,
    NoTokenizer = 3,
    NoDictionary = 4,
}

/// Single C-visible token. `text` is always NUL-terminated when produced by `lt_tokenize`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LtToken {
    pub text: *const c_char,
    /// Byte length of `text` excluding any NUL terminator (or [`LT_NUL_TERMINATED`] on input).
    pub text_len: usize,
    /// Starting character offset in the original input string.
    pub start: u32,
    /// Length in characters in the original input string.
    pub len: u32,
}

/// Match result written by `lt_find_match` and returned inside `LtMatchList`.
///
/// When `lt_find_match` succeeds without finding a match, `offset == LT_NO_MATCH`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LtMatchResult {
    pub kind: LtMatchKind,
    pub offset: u32,
    pub len: u32,
    pub score: f64,
}

/// Opaque heap-allocated list of [`LtToken`] values sharing a single packed UTF-8 buffer.
pub struct LtTokenList {
    items: Vec<LtToken>,
    /// The same tokens for matching, so that `lt_find_match_in` doesn't copy them from `items` on every call.
    tokens: Vec<Token>,
    _arena: Vec<u8>,
}

/// Opaque heap-allocated list of [`LtMatchResult`] values.
pub struct LtMatchList {
    items: Vec<LtMatchResult>,
}

struct LastError {
    code: LtErrorCode,
    message: Vec<u8>,
}

impl LastError {
    const fn empty() -> Self {
        Self {
            code: LtErrorCode::Ok,
            message: Vec::new(),
        }
    }
}

thread_local! {
    static LAST_ERROR: RefCell<LastError> = const { RefCell::new(LastError::empty()) };
}

fn set_error(code: LtErrorCode, msg: &str) {
    LAST_ERROR.with(|slot| {
        let mut guard = slot.borrow_mut();
        guard.code = code;
        guard.message.clear();
        guard.message.reserve(msg.len() + 1);
        for &byte in msg.as_bytes() {
            guard.message.push(if byte == 0 { b' ' } else { byte });
        }
        guard.message.push(0);
    });
}

fn set_library_error(err: &Error) {
    let code = match err {
        Error::NoTokenizer(_) => LtErrorCode::NoTokenizer,
        Error::NoDictionary(_, _) => LtErrorCode::NoDictionary,
        _ => LtErrorCode::InvalidArgument,
    };
    set_error(code, &err.to_string());
}

fn clear_error() {
    LAST_ERROR.with(|slot| {
        let mut guard = slot.borrow_mut();
        guard.code = LtErrorCode::Ok;
        guard.message.clear();
    });
}

fn algorithm_from_ffi(algorithm: LtAlgorithm) -> Result<Algorithm, ()> {
    Algorithm::try_from(algorithm).map_err(|err| {
        set_error(LtErrorCode::InvalidArgument, &err.to_string());
    })
}

fn mode_from_ffi(mode: LtMatchMode) -> Result<MatchMode, ()> {
    let threshold = mode.threshold;
    let rust_mode = match mode.kind {
        LT_MATCH_MODE_KIND_EXACT => MatchMode::Exact,
        LT_MATCH_MODE_KIND_FUZZY => MatchMode::Fuzzy { threshold },
        LT_MATCH_MODE_KIND_BOTH => MatchMode::Both { threshold },
        kind => {
            set_error(
                LtErrorCode::InvalidArgument,
                &format!("unknown match mode kind: {kind}"),
            );
            return Err(());
        }
    };
    rust_mode.validate().map_err(|err| set_library_error(&err))
}

struct TokenTextLabel<'a>(&'a str, usize);

impl std::fmt::Display for TokenTextLabel<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}[{}].text", self.0, self.1)
    }
}

/// # Safety
/// `ptr` must point to readable NUL-terminated bytes when `len == LT_NUL_TERMINATED`, or to `len` readable bytes
/// when `len > 0`.
unsafe fn str_from_ffi<'a>(ptr: *const c_char, len: usize, label: impl std::fmt::Display) -> Result<&'a str, ()> {
    if len == 0 {
        return Ok("");
    }
    if ptr.is_null() {
        set_error(
            LtErrorCode::InvalidArgument,
            &format!("{label} pointer must not be null"),
        );
        return Err(());
    }
    // SAFETY: Caller guarantees pointer validity for the duration of this call.
    let bytes = if len == LT_NUL_TERMINATED {
        unsafe { CStr::from_ptr(ptr) }.to_bytes()
    } else {
        if len > isize::MAX as usize {
            set_error(
                LtErrorCode::InvalidArgument,
                &format!("{label} length exceeds maximum slice size"),
            );
            return Err(());
        }
        unsafe { slice::from_raw_parts(ptr.cast::<u8>(), len) }
    };
    std::str::from_utf8(bytes).map_err(|err| {
        set_error(LtErrorCode::InvalidUtf8, &format!("{label} is not valid UTF-8: {err}"));
    })
}

/// # Safety
/// Every element in `tokens[0..len]` must carry a valid `text` pointer matching `text_len`.
unsafe fn tokens_from_ffi(tokens: *const LtToken, len: usize, label: &str) -> Result<Vec<Token>, ()> {
    if len == 0 {
        return Ok(Vec::new());
    }
    if tokens.is_null() {
        set_error(
            LtErrorCode::InvalidArgument,
            &format!("{label} pointer must not be null"),
        );
        return Err(());
    }
    if len > (isize::MAX as usize) / size_of::<LtToken>() {
        set_error(
            LtErrorCode::InvalidArgument,
            &format!("{label} length exceeds maximum slice size"),
        );
        return Err(());
    }
    // SAFETY: Caller guarantees `tokens` is valid for `len` elements and `len * size_of::<LtToken>() <= isize::MAX`.
    let raw_slice = unsafe { slice::from_raw_parts(tokens, len) };
    let mut out = Vec::with_capacity(len);
    for (index, item) in raw_slice.iter().enumerate() {
        // SAFETY: Caller guarantees each token's text pointer and length are valid.
        let text = unsafe { str_from_ffi(item.text, item.text_len, TokenTextLabel(label, index)) }?;
        out.push(Token {
            text: text.to_owned(),
            start: item.start,
            len: item.len,
        });
    }
    Ok(out)
}

/// What `lt_find_match` writes when nothing matches.
const MISS: LtMatchResult = LtMatchResult {
    kind: LtMatchKind::Exact,
    offset: LT_NO_MATCH,
    len: 0,
    score: 0.0,
};

const fn result_to_ffi(result: MatchResult) -> LtMatchResult {
    match result {
        MatchResult::Exact { offset, len } => LtMatchResult {
            kind: LtMatchKind::Exact,
            offset,
            len,
            score: 1.0,
        },
        MatchResult::Fuzzy { offset, len, score } => LtMatchResult {
            kind: LtMatchKind::Fuzzy,
            offset,
            len,
            score,
        },
    }
}

/// Returns the error code of the last FFI failure on the current thread, or [`LtErrorCode::Ok`].
#[unsafe(no_mangle)]
pub extern "C" fn lt_last_error_code() -> LtErrorCode {
    LAST_ERROR.with(|slot| slot.borrow().code)
}

/// Returns a NUL-terminated error message for the last FFI failure on the current thread (`""` if none).
///
/// The returned pointer remains valid until the next FFI call on the same thread.
#[unsafe(no_mangle)]
pub extern "C" fn lt_last_error_message() -> *const c_char {
    static EMPTY: [u8; 1] = [0];
    LAST_ERROR.with(|slot| {
        let guard = slot.borrow();
        if guard.message.is_empty() {
            EMPTY.as_ptr().cast::<c_char>()
        } else {
            guard.message.as_ptr().cast::<c_char>()
        }
    })
}

/// Clears the last error recorded on the current thread.
#[unsafe(no_mangle)]
pub extern "C" fn lt_clear_error() {
    clear_error();
}

/// Writes the canonical ASCII name of `algorithm` into `out_name` (NUL-terminated) and `out_len` (without NUL).
/// Either `out_name` or `out_len` may be null if unneeded. Returns `false` if `algorithm` is invalid.
///
/// # Safety
/// Non-null `out_name` and `out_len` pointers must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_algorithm_name(
    algorithm: LtAlgorithm,
    out_name: *mut *const c_char,
    out_len: *mut usize,
) -> bool {
    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    let c_name = alg.c_name();
    clear_error();
    if !out_name.is_null() {
        // SAFETY: Caller guarantees `out_name` is writable.
        unsafe { *out_name = c_name.as_ptr() };
    }
    if !out_len.is_null() {
        // SAFETY: Caller guarantees `out_len` is writable.
        unsafe { *out_len = c_name.to_bytes().len() };
    }
    true
}

/// Parses an algorithm name case-insensitively (e.g. `"english"`, `"EarlyModernEnglish"`).
///
/// # Safety
/// `name` must be valid for `name_len` bytes (or NUL-terminated if `name_len == LT_NUL_TERMINATED`), and
/// `out_algorithm` must be non-null and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_algorithm_from_name(
    name: *const c_char,
    name_len: usize,
    out_algorithm: *mut LtAlgorithm,
) -> bool {
    if out_algorithm.is_null() {
        set_error(LtErrorCode::InvalidArgument, "out_algorithm pointer must not be null");
        return false;
    }
    // SAFETY: Caller guarantees `name` is valid for `name_len`.
    let Ok(input) = (unsafe { str_from_ffi(name, name_len, "name") }) else {
        return false;
    };
    let Some(alg) = Algorithm::from_name(input) else {
        set_error(
            LtErrorCode::InvalidArgument,
            &format!("unknown algorithm name: {}", preview_for_error(input)),
        );
        return false;
    };
    clear_error();
    // SAFETY: Caller guarantees `out_algorithm` is writable.
    unsafe { *out_algorithm = alg as LtAlgorithm };
    true
}

/// Returns `true` if `algorithm` uses a Snowball stemmer.
#[unsafe(no_mangle)]
pub extern "C" fn lt_algorithm_is_snowball(algorithm: LtAlgorithm) -> bool {
    Algorithm::try_from(algorithm).is_ok_and(Algorithm::is_snowball)
}

/// Returns `true` if `algorithm` is Japanese, Chinese, or Korean.
#[unsafe(no_mangle)]
pub extern "C" fn lt_algorithm_is_cjk(algorithm: LtAlgorithm) -> bool {
    Algorithm::try_from(algorithm).is_ok_and(Algorithm::is_cjk)
}

/// Returns `true` if `algorithm` is a Southeast Asian language.
#[unsafe(no_mangle)]
pub extern "C" fn lt_algorithm_is_southeast_asian(algorithm: LtAlgorithm) -> bool {
    Algorithm::try_from(algorithm).is_ok_and(Algorithm::is_southeast_asian)
}

/// Sets or clears (`path == NULL`) the runtime Lindera dictionary directory for `algorithm`.
///
/// Writes whether the configuration took effect to `*out_applied` (if non-null) and returns `true`.
/// Without Lindera support for `algorithm`, it doesn't take effect. Returns `false` if `algorithm` is invalid or
/// `path` is invalid UTF-8.
///
/// # Safety
/// Non-null `path` must be a NUL-terminated string, and non-null `out_applied` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_set_dictionary_path(
    algorithm: LtAlgorithm,
    path: *const c_char,
    out_applied: *mut bool,
) -> bool {
    if !out_applied.is_null() {
        // SAFETY: Caller guarantees `out_applied` is writable.
        unsafe { *out_applied = false };
    }
    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    let path_opt = if path.is_null() {
        None
    } else {
        // SAFETY: Non-null `path` is guaranteed NUL-terminated by the caller.
        let Ok(s) = (unsafe { str_from_ffi(path, LT_NUL_TERMINATED, "path") }) else {
            return false;
        };
        Some(std::path::PathBuf::from(s))
    };

    let applied = language_tokenizer::set_dictionary_path(alg, path_opt);
    clear_error();
    if !out_applied.is_null() {
        // SAFETY: Caller guarantees `out_applied` is writable.
        unsafe { *out_applied = applied };
    }
    true
}

/// Sets or clears (`bundle == NULL` with `bundle_len == 0`) a zipped Lindera dictionary bundle for `algorithm`.
///
/// Writes whether the configuration took effect to `*out_applied` (if non-null) and returns `true`.
/// Without `lindera-bundle` and Lindera support for `algorithm`, it doesn't take effect. Returns `false` if
/// `algorithm` is invalid, `bundle` is null with non-zero `bundle_len`, or `bundle` is not a valid Lindera dictionary
/// zip archive.
///
/// # Safety
/// When `bundle_len > 0`, `bundle` must be readable for `bundle_len` bytes, and non-null `out_applied` must be
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_set_dictionary_bundle(
    algorithm: LtAlgorithm,
    bundle: *const u8,
    bundle_len: usize,
    out_applied: *mut bool,
) -> bool {
    if !out_applied.is_null() {
        // SAFETY: Caller guarantees `out_applied` is writable.
        unsafe { *out_applied = false };
    }
    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    let bundle_opt = if bundle.is_null() {
        if bundle_len > 0 {
            set_error(LtErrorCode::InvalidArgument, "bundle pointer must not be null");
            return false;
        }
        None
    } else {
        if bundle_len > isize::MAX as usize {
            set_error(LtErrorCode::InvalidArgument, "bundle length exceeds maximum slice size");
            return false;
        }
        // SAFETY: Caller guarantees `bundle` is readable for `bundle_len` bytes and `bundle_len <= isize::MAX`.
        Some(unsafe { slice::from_raw_parts(bundle, bundle_len) })
    };

    match language_tokenizer::set_dictionary_bundle(alg, bundle_opt) {
        Ok(applied) => {
            clear_error();
            if !out_applied.is_null() {
                // SAFETY: Caller guarantees `out_applied` is writable.
                unsafe { *out_applied = applied };
            }
            true
        }
        Err(err) => {
            set_library_error(&err);
            false
        }
    }
}

/// Selects which embedded Japanese dictionary fallback to use when `japanese-lindera` is enabled.
///
/// Writes whether the selection took effect to `*out_applied` (if non-null) and returns `true`.
/// Without `japanese-lindera`, it doesn't take effect. Returns `false` if `kind` is invalid.
///
/// # Safety
/// Non-null `out_applied` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_set_japanese_embedded_dictionary(
    kind: LtJapaneseDictionaryKind,
    out_applied: *mut bool,
) -> bool {
    if !out_applied.is_null() {
        // SAFETY: Caller guarantees `out_applied` is writable.
        unsafe { *out_applied = false };
    }
    let mapped = match kind {
        LT_JAPANESE_DICTIONARY_KIND_IPADIC => JapaneseDictionaryKind::Ipadic,
        LT_JAPANESE_DICTIONARY_KIND_IPADIC_NEOLOGD => JapaneseDictionaryKind::IpadicNeologd,
        LT_JAPANESE_DICTIONARY_KIND_UNIDIC => JapaneseDictionaryKind::Unidic,
        _ => {
            set_error(
                LtErrorCode::InvalidArgument,
                &format!("unknown Japanese dictionary kind: {kind}"),
            );
            return false;
        }
    };
    let applied = language_tokenizer::set_japanese_embedded_dictionary(mapped);
    clear_error();
    if !out_applied.is_null() {
        // SAFETY: Caller guarantees `out_applied` is writable.
        unsafe { *out_applied = applied };
    }
    true
}

/// Tokenizes `text` using `algorithm`.
///
/// Writes a new [`LtTokenList`] to `*out_tokens`. Failures update the thread-local error.
///
/// # Safety
/// `text` must be readable for `text_len` bytes (or NUL-terminated if `text_len == LT_NUL_TERMINATED`), and
/// `out_tokens` must be non-null and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_tokenize(
    text: *const c_char,
    text_len: usize,
    algorithm: LtAlgorithm,
    case_sensitive: bool,
    out_tokens: *mut *mut LtTokenList,
) -> bool {
    if out_tokens.is_null() {
        set_error(LtErrorCode::InvalidArgument, "out_tokens pointer must not be null");
        return false;
    }
    // SAFETY: Caller guarantees `out_tokens` is writable.
    unsafe { *out_tokens = ptr::null_mut() };

    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    // SAFETY: Caller guarantees `text` is valid for `text_len`.
    let Ok(input) = (unsafe { str_from_ffi(text, text_len, "text") }) else {
        return false;
    };

    let tokens = match language_tokenizer::tokenize(input, alg, case_sensitive) {
        Ok(tokens) => tokens,
        Err(err) => {
            set_library_error(&err);
            return false;
        }
    };

    let total_bytes: usize = tokens.iter().map(|token| token.text.len() + 1).sum();
    let mut arena = Vec::with_capacity(total_bytes);
    for token in &tokens {
        arena.extend_from_slice(token.text.as_bytes());
        arena.push(0);
    }

    let base_ptr = arena.as_ptr();
    let mut items = Vec::with_capacity(tokens.len());
    let mut byte_offset = 0;
    for token in &tokens {
        // SAFETY: `byte_offset < arena.len()`, so `base_ptr.add(byte_offset)` stays inside `_arena`, and `_arena`
        // is stored as a `Vec<u8>` without further reallocation before `LtTokenList` drops.
        let text_ptr = unsafe { base_ptr.add(byte_offset) }.cast::<c_char>();
        items.push(LtToken {
            text: text_ptr,
            text_len: token.text.len(),
            start: token.start,
            len: token.len,
        });
        byte_offset += token.text.len() + 1;
    }

    clear_error();
    let boxed = Box::new(LtTokenList {
        items,
        tokens,
        _arena: arena,
    });
    // SAFETY: Caller guarantees `out_tokens` is writable.
    unsafe { *out_tokens = Box::into_raw(boxed) };
    true
}

/// Counts the words, characters, sentences and paragraphs of `text`, split by `algorithm`.
///
/// Writes the counts to `*out_counts`. Fails with `LT_ERROR_CODE_NO_TOKENIZER` when the library was built without
/// the `count` feature or the backend `algorithm` and `cjk_mode` need, and with `LT_ERROR_CODE_INVALID_ARGUMENT` for
/// an invalid `algorithm`, `cjk_mode` or `text`.
///
/// # Safety
/// `text` must be readable for `text_len` bytes (or NUL-terminated if `text_len == LT_NUL_TERMINATED`), and
/// `out_counts` must be non-null and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_count(
    text: *const c_char,
    text_len: usize,
    algorithm: LtAlgorithm,
    cjk_mode: LtCjkMode,
    out_counts: *mut LtCounts,
) -> bool {
    if out_counts.is_null() {
        set_error(LtErrorCode::InvalidArgument, "out_counts pointer must not be null");
        return false;
    }

    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    if cjk_mode != LT_CJK_MODE_OFFICE && cjk_mode != LT_CJK_MODE_DICTIONARY {
        set_error(LtErrorCode::InvalidArgument, &format!("invalid CJK mode {cjk_mode}"));
        return false;
    }
    // SAFETY: Caller guarantees `text` is valid for `text_len`.
    let Ok(input) = (unsafe { str_from_ffi(text, text_len, "text") }) else {
        return false;
    };

    #[cfg(feature = "count")]
    let counted = language_tokenizer::count(
        input,
        alg,
        if cjk_mode == LT_CJK_MODE_DICTIONARY {
            language_tokenizer::CjkMode::Dictionary
        } else {
            language_tokenizer::CjkMode::Office
        },
    )
    .map(|counts| LtCounts {
        words: counts.words,
        chars: counts.chars,
        chars_no_spaces: counts.chars_no_spaces,
        sentences: counts.sentences,
        paragraphs: counts.paragraphs,
    });
    #[cfg(not(feature = "count"))]
    let counted = {
        let _ = input;
        Err(Error::NoTokenizer(alg))
    };

    match counted {
        Ok(counts) => {
            clear_error();
            // SAFETY: Caller guarantees `out_counts` is writable.
            unsafe { *out_counts = counts };
            true
        }
        Err(err) => {
            set_library_error(&err);
            false
        }
    }
}

/// Returns the number of tokens stored in `tokens` (`0` if `tokens` is null).
///
/// # Safety
/// Non-null `tokens` must point to a live [`LtTokenList`] created by `lt_tokenize`.
#[unsafe(no_mangle)]
pub const unsafe extern "C" fn lt_tokens_len(tokens: *const LtTokenList) -> usize {
    if tokens.is_null() {
        return 0;
    }
    // SAFETY: Caller guarantees `tokens` is a live `LtTokenList`.
    unsafe { (*tokens).items.len() }
}

/// Returns a pointer to the contiguous [`LtToken`] array inside `tokens` (`NULL` if `tokens` is null or empty).
///
/// # Safety
/// Non-null `tokens` must point to a live [`LtTokenList`] created by `lt_tokenize`.
#[unsafe(no_mangle)]
pub const unsafe extern "C" fn lt_tokens_data(tokens: *const LtTokenList) -> *const LtToken {
    if tokens.is_null() {
        return ptr::null();
    }
    // SAFETY: Caller guarantees `tokens` is a live `LtTokenList`.
    let slice = unsafe { &(*tokens).items };
    if slice.is_empty() { ptr::null() } else { slice.as_ptr() }
}

/// Frees an [`LtTokenList`] returned by `lt_tokenize`. Passing `NULL` is a no-op.
///
/// # Safety
/// Non-null `tokens` must have been allocated by `lt_tokenize` and not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_tokens_free(tokens: *mut LtTokenList) {
    if !tokens.is_null() {
        // SAFETY: Caller guarantees unique ownership from `lt_tokenize`.
        drop(unsafe { Box::from_raw(tokens) });
    }
}

/// Writes the first match of `needle` in `haystack` to `*out_match`, or a miss. Shared by both `lt_find_match` entry points.
///
/// # Safety
/// `out_match` must be non-null and writable, and `needle` and its strings valid for `needle_len`.
unsafe fn find_first(
    haystack: Result<&[Token], ()>,
    needle: *const LtToken,
    needle_len: usize,
    algorithm: LtAlgorithm,
    mode: LtMatchMode,
    permissive: bool,
    out_match: *mut LtMatchResult,
) -> bool {
    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    let Ok(rust_mode) = mode_from_ffi(mode) else {
        return false;
    };
    // SAFETY: Caller guarantees `needle` and its strings are valid.
    let (Ok(hay), Ok(ndl)) = (haystack, unsafe { tokens_from_ffi(needle, needle_len, "needle") }) else {
        return false;
    };

    let matched = language_tokenizer::find_match(hay, &ndl, alg, rust_mode, permissive);
    clear_error();
    // SAFETY: Caller guarantees `out_match` is writable.
    unsafe { *out_match = matched.map_or(MISS, result_to_ffi) };
    true
}

/// Writes every match of `needle` in `haystack` to `*out_matches`. Shared by both `lt_find_all_matches` entry points.
///
/// # Safety
/// `out_matches` must be non-null and writable, and `needle` and its strings valid for `needle_len`.
unsafe fn find_every(
    haystack: Result<&[Token], ()>,
    needle: *const LtToken,
    needle_len: usize,
    algorithm: LtAlgorithm,
    mode: LtMatchMode,
    permissive: bool,
    out_matches: *mut *mut LtMatchList,
) -> bool {
    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    let Ok(rust_mode) = mode_from_ffi(mode) else {
        return false;
    };
    // SAFETY: Caller guarantees `needle` and its strings are valid.
    let (Ok(hay), Ok(ndl)) = (haystack, unsafe { tokens_from_ffi(needle, needle_len, "needle") }) else {
        return false;
    };

    let results: Vec<LtMatchResult> = language_tokenizer::find_all_matches(hay, &ndl, alg, rust_mode, permissive)
        .into_iter()
        .map(result_to_ffi)
        .collect();

    clear_error();
    let boxed = Box::new(LtMatchList { items: results });
    // SAFETY: Caller guarantees `out_matches` is writable.
    unsafe { *out_matches = Box::into_raw(boxed) };
    true
}

/// Finds the first match of `needle` within `haystack`.
///
/// Writes the match to `*out_match`. A miss has `offset == LT_NO_MATCH`. Invalid arguments or UTF-8 record an error.
///
/// # Safety
/// `haystack`, `needle`, and their token `text` pointers must be valid for their declared lengths, and `out_match`
/// must be non-null and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_find_match(
    haystack: *const LtToken,
    haystack_len: usize,
    needle: *const LtToken,
    needle_len: usize,
    algorithm: LtAlgorithm,
    mode: LtMatchMode,
    permissive: bool,
    out_match: *mut LtMatchResult,
) -> bool {
    if out_match.is_null() {
        set_error(LtErrorCode::InvalidArgument, "out_match pointer must not be null");
        return false;
    }
    // SAFETY: Caller guarantees `out_match` is writable.
    unsafe { *out_match = MISS };
    // SAFETY: Caller guarantees `haystack` and its strings are valid.
    let haystack = unsafe { tokens_from_ffi(haystack, haystack_len, "haystack") };
    // SAFETY: Caller guarantees the rest, as above.
    unsafe {
        find_first(
            haystack.as_deref().map_err(|&()| ()),
            needle,
            needle_len,
            algorithm,
            mode,
            permissive,
            out_match,
        )
    }
}

/// Like `lt_find_match`, with the haystack taken from a list that `lt_tokenize` returned. This skips copying the
/// haystack on every call, which pays off when searching one text for many needles.
///
/// # Safety
/// `haystack` must point to a live [`LtTokenList`] created by `lt_tokenize`. The other arguments are as for
/// `lt_find_match`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_find_match_in(
    haystack: *const LtTokenList,
    needle: *const LtToken,
    needle_len: usize,
    algorithm: LtAlgorithm,
    mode: LtMatchMode,
    permissive: bool,
    out_match: *mut LtMatchResult,
) -> bool {
    if out_match.is_null() {
        set_error(LtErrorCode::InvalidArgument, "out_match pointer must not be null");
        return false;
    }
    // SAFETY: Caller guarantees `out_match` is writable.
    unsafe { *out_match = MISS };
    if haystack.is_null() {
        set_error(LtErrorCode::InvalidArgument, "haystack pointer must not be null");
        return false;
    }
    // SAFETY: Caller guarantees `haystack` is a live `LtTokenList` and the rest as for `lt_find_match`.
    unsafe {
        find_first(
            Ok(&(*haystack).tokens),
            needle,
            needle_len,
            algorithm,
            mode,
            permissive,
            out_match,
        )
    }
}

/// Finds all matches of `needle` within `haystack`, in haystack order.
///
/// Writes a new [`LtMatchList`] to `*out_matches`.
///
/// # Safety
/// `haystack`, `needle`, and their token `text` pointers must be valid for their declared lengths, and `out_matches`
/// must be non-null and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_find_all_matches(
    haystack: *const LtToken,
    haystack_len: usize,
    needle: *const LtToken,
    needle_len: usize,
    algorithm: LtAlgorithm,
    mode: LtMatchMode,
    permissive: bool,
    out_matches: *mut *mut LtMatchList,
) -> bool {
    if out_matches.is_null() {
        set_error(LtErrorCode::InvalidArgument, "out_matches pointer must not be null");
        return false;
    }
    // SAFETY: Caller guarantees `out_matches` is writable.
    unsafe { *out_matches = ptr::null_mut() };
    // SAFETY: Caller guarantees `haystack` and its strings are valid.
    let haystack = unsafe { tokens_from_ffi(haystack, haystack_len, "haystack") };
    // SAFETY: Caller guarantees the rest, as above.
    unsafe {
        find_every(
            haystack.as_deref().map_err(|&()| ()),
            needle,
            needle_len,
            algorithm,
            mode,
            permissive,
            out_matches,
        )
    }
}

/// Like `lt_find_all_matches`, with the haystack taken from a list that `lt_tokenize` returned. See `lt_find_match_in`.
///
/// # Safety
/// `haystack` must point to a live [`LtTokenList`] created by `lt_tokenize`. The other arguments are as for
/// `lt_find_all_matches`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_find_all_matches_in(
    haystack: *const LtTokenList,
    needle: *const LtToken,
    needle_len: usize,
    algorithm: LtAlgorithm,
    mode: LtMatchMode,
    permissive: bool,
    out_matches: *mut *mut LtMatchList,
) -> bool {
    if out_matches.is_null() {
        set_error(LtErrorCode::InvalidArgument, "out_matches pointer must not be null");
        return false;
    }
    // SAFETY: Caller guarantees `out_matches` is writable.
    unsafe { *out_matches = ptr::null_mut() };
    if haystack.is_null() {
        set_error(LtErrorCode::InvalidArgument, "haystack pointer must not be null");
        return false;
    }
    // SAFETY: Caller guarantees `haystack` is a live `LtTokenList` and the rest as for `lt_find_all_matches`.
    unsafe {
        find_every(
            Ok(&(*haystack).tokens),
            needle,
            needle_len,
            algorithm,
            mode,
            permissive,
            out_matches,
        )
    }
}

/// Returns the number of matches stored in `matches` (`0` if `matches` is null).
///
/// # Safety
/// Non-null `matches` must point to a live [`LtMatchList`] created by `lt_find_all_matches`.
#[unsafe(no_mangle)]
pub const unsafe extern "C" fn lt_matches_len(matches: *const LtMatchList) -> usize {
    if matches.is_null() {
        return 0;
    }
    // SAFETY: Caller guarantees `matches` is a live `LtMatchList`.
    unsafe { (*matches).items.len() }
}

/// Returns a pointer to the contiguous [`LtMatchResult`] array inside `matches` (`NULL` if null or empty).
///
/// # Safety
/// Non-null `matches` must point to a live [`LtMatchList`] created by `lt_find_all_matches`.
#[unsafe(no_mangle)]
pub const unsafe extern "C" fn lt_matches_data(matches: *const LtMatchList) -> *const LtMatchResult {
    if matches.is_null() {
        return ptr::null();
    }
    // SAFETY: Caller guarantees `matches` is a live `LtMatchList`.
    let slice = unsafe { &(*matches).items };
    if slice.is_empty() { ptr::null() } else { slice.as_ptr() }
}

/// Frees an [`LtMatchList`] returned by `lt_find_all_matches`. Passing `NULL` is a no-op.
///
/// # Safety
/// Non-null `matches` must have been allocated by `lt_find_all_matches` and not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lt_matches_free(matches: *mut LtMatchList) {
    if !matches.is_null() {
        // SAFETY: Caller guarantees unique ownership from `lt_find_all_matches`.
        drop(unsafe { Box::from_raw(matches) });
    }
}

#[cfg(test)]
mod tests;
