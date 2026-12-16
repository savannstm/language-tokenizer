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

use language_tokenizer::{Algorithm, Error, MatchMode, MatchResult, Token};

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
    let needs_threshold = matches!(mode.kind, LT_MATCH_MODE_KIND_FUZZY | LT_MATCH_MODE_KIND_BOTH);
    if needs_threshold && (!threshold.is_finite() || !(0.0..=1.0).contains(&threshold)) {
        set_error(
            LtErrorCode::InvalidArgument,
            "match threshold must be a finite value in [0.0, 1.0]",
        );
        return Err(());
    }
    match mode.kind {
        LT_MATCH_MODE_KIND_EXACT => Ok(MatchMode::Exact),
        LT_MATCH_MODE_KIND_FUZZY => Ok(MatchMode::Fuzzy { threshold }),
        LT_MATCH_MODE_KIND_BOTH => Ok(MatchMode::Both { threshold }),
        kind => {
            set_error(
                LtErrorCode::InvalidArgument,
                &format!("unknown match mode kind: {kind}"),
            );
            Err(())
        }
    }
}

struct TokenTextLabel<'a>(&'a str, usize);

impl std::fmt::Display for TokenTextLabel<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}[{}].text", self.0, self.1)
    }
}

fn preview_for_error(input: &str) -> String {
    const MAX_CHARS: usize = 64;
    let mut chars = input.chars();
    let prefix: String = chars.by_ref().take(MAX_CHARS).collect();
    if chars.next().is_some() {
        format!("{prefix:?}...")
    } else {
        format!("{input:?}")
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
/// Returns `false` if `lindera` support is not compiled in, `algorithm` is invalid, or `path` is invalid UTF-8.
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

    #[cfg(any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    ))]
    {
        let applied = language_tokenizer::set_dictionary_path(alg, path_opt);
        clear_error();
        if !out_applied.is_null() {
            // SAFETY: Caller guarantees `out_applied` is writable.
            unsafe { *out_applied = applied };
        }
        true
    }
    #[cfg(not(any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    )))]
    {
        let _ = (alg, path_opt);
        set_error(
            LtErrorCode::NoTokenizer,
            "Lindera dictionary configuration requires building with a *-lindera feature",
        );
        false
    }
}

/// Sets or clears (`bundle == NULL` with `bundle_len == 0`) a zipped Lindera dictionary bundle for `algorithm`.
///
/// Writes whether the configuration took effect to `*out_applied` (if non-null) and returns `true`.
/// Returns `false` if `lindera-bundle` and a `*-lindera` feature are not compiled in, `algorithm` is invalid,
/// `bundle` is null with non-zero `bundle_len`, or `bundle` is not a valid Lindera dictionary zip archive.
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
            set_error(
                LtErrorCode::InvalidArgument,
                "bundle length exceeds maximum slice size",
            );
            return false;
        }
        // SAFETY: Caller guarantees `bundle` is readable for `bundle_len` bytes and `bundle_len <= isize::MAX`.
        Some(unsafe { slice::from_raw_parts(bundle, bundle_len) })
    };

    #[cfg(all(
        feature = "lindera-bundle",
        any(
            feature = "japanese-lindera",
            feature = "chinese-lindera",
            feature = "korean-lindera"
        )
    ))]
    {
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
    #[cfg(not(all(
        feature = "lindera-bundle",
        any(
            feature = "japanese-lindera",
            feature = "chinese-lindera",
            feature = "korean-lindera"
        )
    )))]
    {
        let _ = (alg, bundle_opt);
        set_error(
            LtErrorCode::NoTokenizer,
            "Lindera dictionary bundle configuration requires building with lindera-bundle and a *-lindera feature",
        );
        false
    }
}

/// Selects which embedded Japanese dictionary fallback to use when `japanese-lindera` is enabled.
///
/// Writes whether the selection took effect to `*out_applied` (if non-null) and returns `true`.
/// Returns `false` if `japanese-lindera` is not compiled in or `kind` is invalid.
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
    if !matches!(
        kind,
        LT_JAPANESE_DICTIONARY_KIND_IPADIC
            | LT_JAPANESE_DICTIONARY_KIND_IPADIC_NEOLOGD
            | LT_JAPANESE_DICTIONARY_KIND_UNIDIC
    ) {
        set_error(
            LtErrorCode::InvalidArgument,
            &format!("unknown Japanese dictionary kind: {kind}"),
        );
        return false;
    }

    #[cfg(feature = "japanese-lindera")]
    {
        use language_tokenizer::JapaneseDictionaryKind;

        let mapped = match kind {
            LT_JAPANESE_DICTIONARY_KIND_IPADIC => JapaneseDictionaryKind::Ipadic,
            LT_JAPANESE_DICTIONARY_KIND_IPADIC_NEOLOGD => JapaneseDictionaryKind::IpadicNeologd,
            LT_JAPANESE_DICTIONARY_KIND_UNIDIC => JapaneseDictionaryKind::Unidic,
            _ => unreachable!(),
        };
        let applied = language_tokenizer::set_japanese_embedded_dictionary(mapped);
        clear_error();
        if !out_applied.is_null() {
            // SAFETY: Caller guarantees `out_applied` is writable.
            unsafe { *out_applied = applied };
        }
        true
    }
    #[cfg(not(feature = "japanese-lindera"))]
    {
        set_error(
            LtErrorCode::NoTokenizer,
            "Japanese embedded dictionary selection requires the japanese-lindera feature",
        );
        false
    }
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
    let boxed = Box::new(LtTokenList { items, _arena: arena });
    // SAFETY: Caller guarantees `out_tokens` is writable.
    unsafe { *out_tokens = Box::into_raw(boxed) };
    true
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
    let sentinel = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: LT_NO_MATCH,
        len: 0,
        score: 0.0,
    };
    // SAFETY: Caller guarantees `out_match` is writable.
    unsafe { *out_match = sentinel };

    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    let Ok(rust_mode) = mode_from_ffi(mode) else {
        return false;
    };
    // SAFETY: Caller guarantees `haystack` and `needle` slices and strings are valid.
    let (Ok(hay), Ok(ndl)) = (unsafe {
        (
            tokens_from_ffi(haystack, haystack_len, "haystack"),
            tokens_from_ffi(needle, needle_len, "needle"),
        )
    }) else {
        return false;
    };

    let matched = language_tokenizer::find_match(&hay, &ndl, alg, rust_mode, permissive);
    clear_error();
    // SAFETY: Caller guarantees `out_match` is writable.
    unsafe { *out_match = matched.map_or(sentinel, result_to_ffi) };
    true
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

    let Ok(alg) = algorithm_from_ffi(algorithm) else {
        return false;
    };
    let Ok(rust_mode) = mode_from_ffi(mode) else {
        return false;
    };
    // SAFETY: Caller guarantees `haystack` and `needle` slices and strings are valid.
    let (Ok(hay), Ok(ndl)) = (unsafe {
        (
            tokens_from_ffi(haystack, haystack_len, "haystack"),
            tokens_from_ffi(needle, needle_len, "needle"),
        )
    }) else {
        return false;
    };

    let results: Vec<LtMatchResult> = language_tokenizer::find_all_matches(&hay, &ndl, alg, rust_mode, permissive)
        .into_iter()
        .map(result_to_ffi)
        .collect();

    clear_error();
    let boxed = Box::new(LtMatchList { items: results });
    // SAFETY: Caller guarantees `out_matches` is writable.
    unsafe { *out_matches = Box::into_raw(boxed) };
    true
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
mod tests {
    use super::*;

    #[test]
    fn algorithm_name_validates_discriminants() {
        let mut name_ptr = ptr::null();
        let mut name_len = 0;
        assert!(unsafe { lt_algorithm_name(LT_ALGORITHM_ENGLISH, &raw mut name_ptr, &raw mut name_len) });
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
        let name = unsafe { std::str::from_utf8(slice::from_raw_parts(name_ptr.cast::<u8>(), name_len)) }.unwrap();
        assert_eq!(name, "English");

        let mut parsed = LT_ALGORITHM_NONE;
        assert!(unsafe { lt_algorithm_from_name(c"earlymodernenglish".as_ptr(), LT_NUL_TERMINATED, &raw mut parsed) });
        assert_eq!(parsed, LT_ALGORITHM_EARLY_MODERN_ENGLISH);

        assert!(!unsafe { lt_algorithm_name(99, &raw mut name_ptr, &raw mut name_len) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
        assert!(!lt_algorithm_is_snowball(99));
        assert!(!lt_algorithm_is_cjk(99));
        assert!(!lt_algorithm_is_southeast_asian(99));
    }

    #[test]
    fn algorithm_from_name_validates_input() {
        let mut parsed = LT_ALGORITHM_NONE;
        assert!(!unsafe { lt_algorithm_from_name(c"bogus".as_ptr(), 5, &raw mut parsed) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
        assert!(!unsafe { lt_algorithm_from_name(c"english".as_ptr(), 7, ptr::null_mut()) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
        lt_clear_error();
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
        assert_eq!(unsafe { CStr::from_ptr(lt_last_error_message()) }.to_bytes(), b"");
    }

    #[test]
    fn tokenize_validates_inputs() {
        let mut list = ptr::null_mut();
        assert!(!unsafe { lt_tokenize(c"hi".as_ptr(), 2, 99, false, &raw mut list) });
        assert!(list.is_null());
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        assert!(!unsafe { lt_tokenize(ptr::null(), 1, LT_ALGORITHM_ENGLISH, false, &raw mut list) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        let invalid_utf8 = [0xFFu8, 0xFE];
        assert!(!unsafe {
            lt_tokenize(
                invalid_utf8.as_ptr().cast::<c_char>(),
                invalid_utf8.len(),
                LT_ALGORITHM_ENGLISH,
                false,
                &raw mut list,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);

        assert!(!unsafe { lt_tokenize(c"hi".as_ptr(), 2, LT_ALGORITHM_ENGLISH, false, ptr::null_mut()) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        assert!(!unsafe { lt_tokenize(ptr::null(), 0, LT_ALGORITHM_NONE, false, &raw mut list) });
        assert_eq!(lt_last_error_code(), LtErrorCode::NoTokenizer);
    }

    #[test]
    fn null_helpers_accept_null_pointers() {
        unsafe {
            lt_tokens_free(ptr::null_mut());
            lt_matches_free(ptr::null_mut());
        }
        assert_eq!(unsafe { lt_tokens_len(ptr::null()) }, 0);
        assert!(unsafe { lt_tokens_data(ptr::null()) }.is_null());
        assert_eq!(unsafe { lt_matches_len(ptr::null()) }, 0);
        assert!(unsafe { lt_matches_data(ptr::null()) }.is_null());
    }

    #[test]
    fn dictionary_setters_validate_inputs() {
        let mut applied = true;
        assert!(!unsafe { lt_set_japanese_embedded_dictionary(99, &raw mut applied) });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        applied = true;
        assert!(!unsafe { lt_set_dictionary_path(99, c"/tmp".as_ptr(), &raw mut applied) });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        applied = true;
        let bad_path = [0xFFu8, 0];
        assert!(!unsafe {
            lt_set_dictionary_path(
                LT_ALGORITHM_JAPANESE,
                bad_path.as_ptr().cast::<c_char>(),
                &raw mut applied,
            )
        });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);

        applied = true;
        assert!(!unsafe { lt_set_dictionary_bundle(99, ptr::null(), 0, &raw mut applied) });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        applied = true;
        assert!(!unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, ptr::null(), 4, &raw mut applied) });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        #[cfg(all(feature = "lindera-bundle", feature = "japanese-lindera"))]
        {
            applied = true;
            assert!(!unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, b"bad".as_ptr(), 3, &raw mut applied) });
            assert!(!applied);
            assert_eq!(lt_last_error_code(), LtErrorCode::NoDictionary);
            assert!(unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, ptr::null(), 0, &raw mut applied) });
            assert!(applied);
        }

        #[cfg(not(all(
            feature = "lindera-bundle",
            any(
                feature = "japanese-lindera",
                feature = "chinese-lindera",
                feature = "korean-lindera"
            )
        )))]
        {
            applied = true;
            assert!(!unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, ptr::null(), 0, &raw mut applied) });
            assert!(!applied);
            assert_eq!(lt_last_error_code(), LtErrorCode::NoTokenizer);
        }

        #[cfg(feature = "japanese-lindera")]
        {
            assert!(unsafe {
                lt_set_japanese_embedded_dictionary(LT_JAPANESE_DICTIONARY_KIND_IPADIC, &raw mut applied)
            });
            assert!(applied);
            assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, c"/tmp/dict".as_ptr(), &raw mut applied) });
            assert!(applied);
            assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, ptr::null(), &raw mut applied) });
            assert!(applied);
        }
    }

    #[test]
    fn match_validates_inputs() {
        let tok = LtToken {
            text: c"cat".as_ptr(),
            text_len: 3,
            start: u32::MAX,
            len: 1,
        };
        let mut matched = LtMatchResult {
            kind: LtMatchKind::Exact,
            offset: 0,
            len: 0,
            score: 0.0,
        };
        assert!(!unsafe {
            lt_find_match(
                &raw const tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                LtMatchMode {
                    kind: 99,
                    threshold: 0.5,
                },
                false,
                &raw mut matched,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        for threshold in [f64::NAN, f64::INFINITY, -0.1, 1.5] {
            assert!(!unsafe {
                lt_find_match(
                    &raw const tok,
                    1,
                    &raw const tok,
                    1,
                    LT_ALGORITHM_ENGLISH,
                    LtMatchMode {
                        kind: LT_MATCH_MODE_KIND_FUZZY,
                        threshold,
                    },
                    false,
                    &raw mut matched,
                )
            });
            assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
        }
    }

    #[test]
    fn exact_match_saturates_u32_offsets() {
        let tok = LtToken {
            text: c"cat".as_ptr(),
            text_len: 3,
            start: u32::MAX,
            len: 1,
        };
        let mut matched = LtMatchResult {
            kind: LtMatchKind::Exact,
            offset: 0,
            len: 0,
            score: 0.0,
        };
        assert!(unsafe {
            lt_find_match(
                &raw const tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                LtMatchMode {
                    kind: LT_MATCH_MODE_KIND_EXACT,
                    threshold: 0.0,
                },
                false,
                &raw mut matched,
            )
        });
        assert_eq!(matched.offset, u32::MAX);
        assert_eq!(matched.len, 0);
    }

    #[test]
    fn match_validates_token_slices() {
        let tok = LtToken {
            text: c"cat".as_ptr(),
            text_len: 3,
            start: u32::MAX,
            len: 1,
        };
        let mut matched = LtMatchResult {
            kind: LtMatchKind::Exact,
            offset: 0,
            len: 0,
            score: 0.0,
        };
        assert!(!unsafe {
            lt_find_match(
                ptr::null(),
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                LtMatchMode {
                    kind: LT_MATCH_MODE_KIND_EXACT,
                    threshold: 0.0,
                },
                false,
                &raw mut matched,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        let null_text_tok = LtToken {
            text: ptr::null(),
            text_len: 1,
            start: 0,
            len: 1,
        };
        assert!(!unsafe {
            lt_find_match(
                &raw const null_text_tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                LtMatchMode {
                    kind: LT_MATCH_MODE_KIND_EXACT,
                    threshold: 0.0,
                },
                false,
                &raw mut matched,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        let invalid_utf8 = [0xFFu8, 0xFE];
        let bad_utf8_tok = LtToken {
            text: invalid_utf8.as_ptr().cast::<c_char>(),
            text_len: invalid_utf8.len(),
            start: 0,
            len: 1,
        };
        let mut all_matches = ptr::null_mut();
        assert!(!unsafe {
            lt_find_all_matches(
                &raw const bad_utf8_tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                LtMatchMode {
                    kind: LT_MATCH_MODE_KIND_EXACT,
                    threshold: 0.0,
                },
                false,
                &raw mut all_matches,
            )
        });
        assert!(all_matches.is_null());
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);

        assert!(unsafe {
            lt_find_match(
                ptr::null(),
                0,
                ptr::null(),
                0,
                LT_ALGORITHM_ENGLISH,
                LtMatchMode {
                    kind: LT_MATCH_MODE_KIND_EXACT,
                    threshold: 0.0,
                },
                false,
                &raw mut matched,
            )
        });
        assert_eq!(matched.offset, LT_NO_MATCH);
    }

    #[cfg(feature = "snowball")]
    #[test]
    fn find_match_covers_exact_fuzzy_both_and_permissive() {
        let mut hay = ptr::null_mut();
        let mut ndl = ptr::null_mut();
        assert!(unsafe {
            lt_tokenize(
                c"Running Foxes and colour".as_ptr(),
                LT_NUL_TERMINATED,
                LT_ALGORITHM_ENGLISH,
                true,
                &raw mut hay,
            )
        });
        assert!(unsafe {
            lt_tokenize(
                c"running foxes".as_ptr(),
                LT_NUL_TERMINATED,
                LT_ALGORITHM_ENGLISH,
                true,
                &raw mut ndl,
            )
        });

        let mut matched = LtMatchResult {
            kind: LtMatchKind::Exact,
            offset: 0,
            len: 0,
            score: 0.0,
        };
        let exact = LtMatchMode {
            kind: LT_MATCH_MODE_KIND_EXACT,
            threshold: 0.0,
        };
        assert!(unsafe {
            lt_find_match(
                lt_tokens_data(hay),
                lt_tokens_len(hay),
                lt_tokens_data(ndl),
                lt_tokens_len(ndl),
                LT_ALGORITHM_ENGLISH,
                exact,
                false,
                &raw mut matched,
            )
        });
        assert_eq!(matched.offset, LT_NO_MATCH);

        assert!(unsafe {
            lt_find_match(
                lt_tokens_data(hay),
                lt_tokens_len(hay),
                lt_tokens_data(ndl),
                lt_tokens_len(ndl),
                LT_ALGORITHM_ENGLISH,
                exact,
                true,
                &raw mut matched,
            )
        });
        assert_eq!(matched.kind, LtMatchKind::Exact);
        assert_eq!((matched.offset, matched.len), (0, 13));

        let color_tok = LtToken {
            text: c"color".as_ptr(),
            text_len: LT_NUL_TERMINATED,
            start: 0,
            len: 5,
        };
        let both = LtMatchMode {
            kind: LT_MATCH_MODE_KIND_BOTH,
            threshold: 0.8,
        };
        assert!(unsafe {
            lt_find_match(
                lt_tokens_data(hay),
                lt_tokens_len(hay),
                &raw const color_tok,
                1,
                LT_ALGORITHM_ENGLISH,
                both,
                false,
                &raw mut matched,
            )
        });
        assert_eq!(matched.kind, LtMatchKind::Fuzzy);
        assert_eq!((matched.offset, matched.len), (18, 6));
        assert!(matched.score >= 0.8);

        unsafe {
            lt_tokens_free(ndl);
            lt_tokens_free(hay);
        }
    }

    #[cfg(feature = "snowball")]
    #[test]
    fn tokenize_and_find_all_matches_round_trip() {
        let mut hay = ptr::null_mut();
        let mut ndl = ptr::null_mut();
        assert!(unsafe {
            lt_tokenize(
                c"a a a".as_ptr(),
                LT_NUL_TERMINATED,
                LT_ALGORITHM_ENGLISH,
                false,
                &raw mut hay,
            )
        });
        assert!(unsafe { lt_tokenize(c"a a".as_ptr(), 3, LT_ALGORITHM_ENGLISH, false, &raw mut ndl) });

        let mut matches = ptr::null_mut();
        assert!(unsafe {
            lt_find_all_matches(
                lt_tokens_data(hay),
                lt_tokens_len(hay),
                lt_tokens_data(ndl),
                lt_tokens_len(ndl),
                LT_ALGORITHM_ENGLISH,
                LtMatchMode {
                    kind: LT_MATCH_MODE_KIND_EXACT,
                    threshold: 0.0,
                },
                false,
                &raw mut matches,
            )
        });
        assert_eq!(unsafe { lt_matches_len(matches) }, 2);
        let slice = unsafe { slice::from_raw_parts(lt_matches_data(matches), lt_matches_len(matches)) };
        assert_eq!((slice[0].offset, slice[0].len), (0, 3));
        assert_eq!((slice[1].offset, slice[1].len), (2, 3));

        unsafe {
            lt_matches_free(matches);
            lt_tokens_free(ndl);
            lt_tokens_free(hay);
        }
    }

    #[test]
    fn algorithm_name_accepts_either_null_output() {
        let mut name_len = 0;
        assert!(unsafe { lt_algorithm_name(LT_ALGORITHM_ENGLISH, ptr::null_mut(), &raw mut name_len) });
        assert_eq!(name_len, 7);

        let mut name_ptr = ptr::null();
        assert!(unsafe { lt_algorithm_name(LT_ALGORITHM_ENGLISH, &raw mut name_ptr, ptr::null_mut()) });
        assert_eq!(unsafe { CStr::from_ptr(name_ptr) }.to_bytes(), b"English");

        assert!(unsafe { lt_algorithm_name(LT_ALGORITHM_ENGLISH, ptr::null_mut(), ptr::null_mut()) });
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
    }

    #[test]
    fn algorithm_from_name_rejects_invalid_utf8() {
        let mut parsed = LT_ALGORITHM_NONE;
        let invalid = [0xFFu8, 0];
        assert!(!unsafe {
            lt_algorithm_from_name(invalid.as_ptr().cast::<c_char>(), LT_NUL_TERMINATED, &raw mut parsed)
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);

        assert!(!unsafe { lt_algorithm_from_name(invalid.as_ptr().cast::<c_char>(), 1, &raw mut parsed) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);
        assert_eq!(parsed, LT_ALGORITHM_NONE);
    }

    #[test]
    fn last_error_message_names_the_failing_value() {
        assert!(!unsafe { lt_algorithm_name(99, ptr::null_mut(), ptr::null_mut()) });
        let message = unsafe { CStr::from_ptr(lt_last_error_message()) }.to_str().unwrap();
        assert!(message.contains("99"), "{message}");

        lt_clear_error();
        assert_eq!(unsafe { CStr::from_ptr(lt_last_error_message()) }.to_bytes(), b"");
    }

    #[cfg(feature = "japanese-lindera")]
    #[test]
    fn dictionary_setters_accept_null_out_applied() {
        assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, c"/tmp/dict".as_ptr(), ptr::null_mut()) });
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
        assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, ptr::null(), ptr::null_mut()) });

        assert!(unsafe { lt_set_japanese_embedded_dictionary(LT_JAPANESE_DICTIONARY_KIND_IPADIC, ptr::null_mut()) });
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
    }

    #[cfg(feature = "japanese-lindera")]
    #[test]
    fn japanese_embedded_dictionary_setter_accepts_each_kind() {
        let mut applied = false;
        for kind in [
            LT_JAPANESE_DICTIONARY_KIND_IPADIC_NEOLOGD,
            LT_JAPANESE_DICTIONARY_KIND_UNIDIC,
        ] {
            assert!(unsafe { lt_set_japanese_embedded_dictionary(kind, &raw mut applied) });
            assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
        }
    }

    #[cfg(all(feature = "japanese-lindera", feature = "lindera-bundle"))]
    #[test]
    fn dictionary_bundle_setter_accepts_null_out_applied_and_rejects_truncated_zip() {
        assert!(unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, ptr::null(), 0, ptr::null_mut()) });
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);

        let truncated = b"PK\x03\x04truncated";
        let mut applied = true;
        assert!(!unsafe {
            lt_set_dictionary_bundle(
                LT_ALGORITHM_JAPANESE,
                truncated.as_ptr(),
                truncated.len(),
                &raw mut applied,
            )
        });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::NoDictionary);
    }

    #[cfg(feature = "snowball")]
    #[test]
    fn find_match_fuzzy_mode_reports_fuzzy_kind() {
        let mut hay = ptr::null_mut();
        assert!(unsafe {
            lt_tokenize(
                c"colour".as_ptr(),
                LT_NUL_TERMINATED,
                LT_ALGORITHM_ENGLISH,
                true,
                &raw mut hay,
            )
        });

        let color = LtToken {
            text: c"color".as_ptr(),
            text_len: LT_NUL_TERMINATED,
            start: 0,
            len: 5,
        };
        let mut matched = LtMatchResult {
            kind: LtMatchKind::Exact,
            offset: 0,
            len: 0,
            score: 0.0,
        };
        let fuzzy = LtMatchMode {
            kind: LT_MATCH_MODE_KIND_FUZZY,
            threshold: 0.8,
        };
        assert!(unsafe {
            lt_find_match(
                lt_tokens_data(hay),
                lt_tokens_len(hay),
                &raw const color,
                1,
                LT_ALGORITHM_ENGLISH,
                fuzzy,
                false,
                &raw mut matched,
            )
        });
        assert_eq!(matched.kind, LtMatchKind::Fuzzy);
        assert!(matched.score >= 0.8);

        unsafe { lt_tokens_free(hay) };
    }

    #[test]
    fn find_calls_reject_bad_arguments_before_matching() {
        let tok = LtToken {
            text: c"cat".as_ptr(),
            text_len: 3,
            start: 0,
            len: 1,
        };
        let exact = LtMatchMode {
            kind: LT_MATCH_MODE_KIND_EXACT,
            threshold: 0.0,
        };
        let bad_kind = LtMatchMode {
            kind: 99,
            threshold: 0.0,
        };
        let mut matched = LtMatchResult {
            kind: LtMatchKind::Exact,
            offset: 0,
            len: 0,
            score: 0.0,
        };

        assert!(!unsafe {
            lt_find_match(
                &raw const tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                exact,
                false,
                ptr::null_mut(),
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        assert!(!unsafe { lt_find_match(&raw const tok, 1, &raw const tok, 1, 99, exact, false, &raw mut matched) });
        assert_eq!(
            (lt_last_error_code(), matched.offset),
            (LtErrorCode::InvalidArgument, LT_NO_MATCH)
        );

        assert!(!unsafe {
            lt_find_match(
                &raw const tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                bad_kind,
                false,
                &raw mut matched,
            )
        });
        assert_eq!(
            (lt_last_error_code(), matched.offset),
            (LtErrorCode::InvalidArgument, LT_NO_MATCH)
        );

        let mut all = ptr::null_mut();
        assert!(!unsafe {
            lt_find_all_matches(
                &raw const tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                exact,
                false,
                ptr::null_mut(),
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        assert!(!unsafe { lt_find_all_matches(&raw const tok, 1, &raw const tok, 1, 99, exact, false, &raw mut all) });
        assert!(all.is_null());
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        assert!(!unsafe {
            lt_find_all_matches(
                &raw const tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                bad_kind,
                false,
                &raw mut all,
            )
        });
        assert!(all.is_null());
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    }

    #[cfg(feature = "snowball")]
    #[test]
    fn empty_results_have_zero_length_and_null_data() {
        let mut list = ptr::null_mut();
        assert!(unsafe { lt_tokenize(c"".as_ptr(), 0, LT_ALGORITHM_ENGLISH, false, &raw mut list) });
        assert!(!list.is_null());
        assert_eq!(unsafe { lt_tokens_len(list) }, 0);
        assert!(unsafe { lt_tokens_data(list) }.is_null());
        unsafe { lt_tokens_free(list) };

        let cat = LtToken {
            text: c"cat".as_ptr(),
            text_len: LT_NUL_TERMINATED,
            start: 0,
            len: 3,
        };
        let dog = LtToken {
            text: c"dog".as_ptr(),
            text_len: LT_NUL_TERMINATED,
            start: 0,
            len: 3,
        };
        let exact = LtMatchMode {
            kind: LT_MATCH_MODE_KIND_EXACT,
            threshold: 0.0,
        };
        let mut matches = ptr::null_mut();
        assert!(unsafe {
            lt_find_all_matches(
                &raw const cat,
                1,
                &raw const dog,
                1,
                LT_ALGORITHM_ENGLISH,
                exact,
                false,
                &raw mut matches,
            )
        });
        assert_eq!(unsafe { lt_matches_len(matches) }, 0);
        assert!(unsafe { lt_matches_data(matches) }.is_null());
        unsafe { lt_matches_free(matches) };
    }

    #[test]
    fn rejects_oversized_lengths_null_nul_terminated_and_truncates_long_name_errors() {
        let mut list = ptr::null_mut();
        assert!(!unsafe {
            lt_tokenize(
                c"hello".as_ptr(),
                usize::MAX - 1,
                LT_ALGORITHM_ENGLISH,
                false,
                &raw mut list,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        assert!(!unsafe { lt_tokenize(ptr::null(), LT_NUL_TERMINATED, LT_ALGORITHM_ENGLISH, false, &raw mut list) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        let mut alg = LT_ALGORITHM_NONE;
        assert!(!unsafe { lt_algorithm_from_name(ptr::null(), LT_NUL_TERMINATED, &raw mut alg) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
        assert!(!unsafe { lt_algorithm_from_name(ptr::null(), 0, &raw mut alg) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        let long_name = "x".repeat(200);
        assert!(!unsafe { lt_algorithm_from_name(long_name.as_ptr().cast(), long_name.len(), &raw mut alg) });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
        let msg = unsafe { CStr::from_ptr(lt_last_error_message()) }.to_str().unwrap();
        assert!(msg.len() < 120, "error message should be truncated: {msg}");

        let tok = LtToken {
            text: c"a".as_ptr(),
            text_len: 1,
            start: 0,
            len: 1,
        };
        let exact = LtMatchMode {
            kind: LT_MATCH_MODE_KIND_EXACT,
            threshold: 0.0,
        };
        let mut out = LtMatchResult {
            kind: LtMatchKind::Exact,
            offset: 0,
            len: 0,
            score: 0.0,
        };
        assert!(!unsafe {
            lt_find_match(
                &raw const tok,
                LT_NUL_TERMINATED,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                exact,
                false,
                &raw mut out,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        let mut applied = false;
        let byte = 0u8;
        assert!(!unsafe {
            lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, &raw const byte, LT_NUL_TERMINATED, &raw mut applied)
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        // Subsequent succeeding call clears the previous error state.
        assert!(unsafe { lt_algorithm_from_name(c"english".as_ptr(), LT_NUL_TERMINATED, &raw mut alg) });
        assert_eq!(alg, LT_ALGORITHM_ENGLISH);
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
    }

    #[cfg(not(any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    )))]
    #[test]
    fn dictionary_setters_report_no_tokenizer_when_lindera_is_disabled() {
        let mut applied = true;
        assert!(!unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, c"/tmp".as_ptr(), &raw mut applied) });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::NoTokenizer);

        applied = true;
        assert!(!unsafe { lt_set_japanese_embedded_dictionary(LT_JAPANESE_DICTIONARY_KIND_IPADIC, &raw mut applied) });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::NoTokenizer);
    }

    #[test]
    fn find_all_matches_handles_fuzzy_both_permissive_and_errors() {
        let hay = [
            LtToken {
                text: c"Colour".as_ptr(),
                text_len: LT_NUL_TERMINATED,
                start: 0,
                len: 6,
            },
            LtToken {
                text: c"Color".as_ptr(),
                text_len: LT_NUL_TERMINATED,
                start: 7,
                len: 5,
            },
        ];
        let ndl = [LtToken {
            text: c"color".as_ptr(),
            text_len: LT_NUL_TERMINATED,
            start: 0,
            len: 5,
        }];
        let mut matches = ptr::null_mut();

        let both = LtMatchMode {
            kind: LT_MATCH_MODE_KIND_BOTH,
            threshold: 0.75,
        };
        assert!(unsafe {
            lt_find_all_matches(
                hay.as_ptr(),
                hay.len(),
                ndl.as_ptr(),
                ndl.len(),
                LT_ALGORITHM_ENGLISH,
                both,
                true,
                &raw mut matches,
            )
        });
        assert_eq!(unsafe { lt_matches_len(matches) }, 2);
        let slice = unsafe { slice::from_raw_parts(lt_matches_data(matches), lt_matches_len(matches)) };
        assert_eq!(slice[0].kind, LtMatchKind::Fuzzy);
        assert_eq!(slice[0].offset, 0);
        assert_eq!(slice[1].kind, LtMatchKind::Exact);
        assert_eq!(slice[1].offset, 7);
        unsafe { lt_matches_free(matches) };

        let bad_threshold = LtMatchMode {
            kind: LT_MATCH_MODE_KIND_FUZZY,
            threshold: 1.5,
        };
        assert!(!unsafe {
            lt_find_all_matches(
                hay.as_ptr(),
                hay.len(),
                ndl.as_ptr(),
                ndl.len(),
                LT_ALGORITHM_ENGLISH,
                bad_threshold,
                false,
                &raw mut matches,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

        let bad_utf8 = [0xFFu8, 0xFEu8];
        let bad_tok = LtToken {
            text: bad_utf8.as_ptr().cast(),
            text_len: bad_utf8.len(),
            start: 0,
            len: 2,
        };
        assert!(!unsafe {
            lt_find_all_matches(
                hay.as_ptr(),
                hay.len(),
                &raw const bad_tok,
                1,
                LT_ALGORITHM_ENGLISH,
                both,
                false,
                &raw mut matches,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);
    }
}
