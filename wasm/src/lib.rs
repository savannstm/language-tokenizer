//! Tokenize a string and match words against the original text.
//!
//! ```js
//! const words = api.tokenize("running foxes", api.Algorithm.English, false);
//! console.log(words.map(word => word.text));
//! ```
#![allow(clippy::float_cmp, clippy::missing_const_for_fn)]

use js_sys::{Array, Object, Reflect};
use language_tokenizer::{Algorithm, JapaneseDictionaryKind, MatchMode, MatchResult, Token, preview_for_error};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TS_TYPES: &str = r#"
export interface Token {
    text: string;
    start: number;
    len: number;
}

export interface MatchResult {
    kind: "exact" | "fuzzy";
    offset: number;
    len: number;
    score?: number;
}

export interface Counts {
    words: number;
    chars: number;
    charsNoSpaces: number;
    sentences: number;
    paragraphs: number;
}
"#;

/// Language / tokenization algorithm identifier exposed to JavaScript and TypeScript.
#[wasm_bindgen(js_name = Algorithm)]
#[repr(i8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WasmAlgorithm {
    None = -1,
    Arabic = 0,
    Armenian = 1,
    Basque = 2,
    Catalan = 3,
    Czech = 4,
    Danish = 5,
    Dutch = 6,
    DutchPorter = 7,
    EarlyModernEnglish = 8,
    English = 9,
    Esperanto = 10,
    Estonian = 11,
    Finnish = 12,
    French = 13,
    German = 14,
    Greek = 15,
    Hindi = 16,
    Hungarian = 17,
    Indonesian = 18,
    Irish = 19,
    Italian = 20,
    Lithuanian = 21,
    Lovins = 22,
    Nepali = 23,
    Norwegian = 24,
    Persian = 25,
    Polish = 26,
    Porter = 27,
    Portuguese = 28,
    Romanian = 29,
    Russian = 30,
    Serbian = 31,
    Sesotho = 32,
    Spanish = 33,
    Swedish = 34,
    Tamil = 35,
    Turkish = 36,
    Ukrainian = 37,
    Yiddish = 38,
    Japanese = 39,
    Chinese = 40,
    Korean = 41,
    Thai = 42,
    Burmese = 43,
    Lao = 44,
    Khmer = 45,
}

/// Embedded Japanese dictionary selection for optional `japanese-lindera` builds.
#[wasm_bindgen(js_name = JapaneseDictionaryKind)]
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WasmJapaneseDictionaryKind {
    Ipadic = 0,
    IpadicNeologd = 1,
    Unidic = 2,
}

/// How `count` counts Chinese, Japanese and Korean words.
#[wasm_bindgen(js_name = CjkMode)]
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WasmCjkMode {
    /// Every Han character, hiragana and katakana is one word, like in Word and `LibreOffice`.
    Office = 0,
    /// Words come from the dictionary or ICU backend of the algorithm.
    Dictionary = 1,
}

/// Token matching strategy selector.
#[wasm_bindgen(js_name = MatchModeKind)]
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WasmMatchModeKind {
    Exact = 0,
    Fuzzy = 1,
    Both = 2,
}

/// Configuration for `findMatch` and `findAllMatches`.
#[wasm_bindgen(js_name = MatchMode)]
#[derive(Clone, Copy, Debug)]
pub struct WasmMatchMode {
    inner: MatchMode,
}

#[wasm_bindgen(js_class = MatchMode)]
impl WasmMatchMode {
    /// Creates an exact match mode.
    #[must_use]
    pub fn exact() -> Self {
        Self {
            inner: MatchMode::Exact,
        }
    }

    /// Creates a fuzzy match mode with a threshold in `[0.0, 1.0]`.
    ///
    /// # Errors
    /// Returns a JS error if `threshold` is not finite or outside `[0.0, 1.0]`.
    pub fn fuzzy(threshold: f64) -> Result<Self, JsError> {
        Self::checked(MatchMode::Fuzzy { threshold })
    }

    /// Creates a mode that prefers an exact match and falls back to fuzzy matching.
    ///
    /// # Errors
    /// Returns a JS error if `threshold` is not finite or outside `[0.0, 1.0]`.
    pub fn both(threshold: f64) -> Result<Self, JsError> {
        Self::checked(MatchMode::Both { threshold })
    }

    fn checked(mode: MatchMode) -> Result<Self, JsError> {
        Ok(Self {
            inner: mode.validate().map_err(|err| JsError::new(&err.to_string()))?,
        })
    }

    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn kind(&self) -> WasmMatchModeKind {
        match self.inner {
            MatchMode::Exact => WasmMatchModeKind::Exact,
            MatchMode::Fuzzy { .. } => WasmMatchModeKind::Fuzzy,
            MatchMode::Both { .. } => WasmMatchModeKind::Both,
        }
    }

    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn threshold(&self) -> f64 {
        match self.inner {
            MatchMode::Exact => 1.0,
            MatchMode::Fuzzy { threshold } | MatchMode::Both { threshold } => threshold,
        }
    }
}

const _: () = assert!(WasmAlgorithm::Khmer as i8 == Algorithm::LAST_DISCRIMINANT);

const fn to_algorithm(algorithm: WasmAlgorithm) -> Algorithm {
    // SAFETY: `WasmAlgorithm` is `#[repr(i8)]` with the exact same `-1..=45` discriminants as `Algorithm`.
    unsafe { std::mem::transmute::<i8, Algorithm>(algorithm as i8) }
}

struct JsKeys {
    text: JsValue,
    start: JsValue,
    len: JsValue,
    kind: JsValue,
    offset: JsValue,
    score: JsValue,
    exact: JsValue,
    fuzzy: JsValue,
}

thread_local! {
    static JS_KEYS: JsKeys = JsKeys {
        text: JsValue::from_str("text"),
        start: JsValue::from_str("start"),
        len: JsValue::from_str("len"),
        kind: JsValue::from_str("kind"),
        offset: JsValue::from_str("offset"),
        score: JsValue::from_str("score"),
        exact: JsValue::from_str("exact"),
        fuzzy: JsValue::from_str("fuzzy"),
    };
}

fn js_token_from_rust(token: &Token) -> Object {
    let obj = Object::new();
    JS_KEYS.with(|keys| {
        let _ = Reflect::set(&obj, &keys.text, &JsValue::from_str(&token.text));
        let _ = Reflect::set(&obj, &keys.start, &JsValue::from_f64(f64::from(token.start)));
        let _ = Reflect::set(&obj, &keys.len, &JsValue::from_f64(f64::from(token.len)));
    });
    obj
}

fn js_match_from_rust(result: MatchResult) -> Object {
    let obj = Object::new();
    JS_KEYS.with(|keys| match result {
        MatchResult::Exact { offset, len } => {
            let _ = Reflect::set(&obj, &keys.kind, &keys.exact);
            let _ = Reflect::set(&obj, &keys.offset, &JsValue::from_f64(f64::from(offset)));
            let _ = Reflect::set(&obj, &keys.len, &JsValue::from_f64(f64::from(len)));
        }
        MatchResult::Fuzzy { offset, len, score } => {
            let _ = Reflect::set(&obj, &keys.kind, &keys.fuzzy);
            let _ = Reflect::set(&obj, &keys.offset, &JsValue::from_f64(f64::from(offset)));
            let _ = Reflect::set(&obj, &keys.len, &JsValue::from_f64(f64::from(len)));
            let _ = Reflect::set(&obj, &keys.score, &JsValue::from_f64(score));
        }
    });
    obj
}

fn parse_u32_f64(raw: f64) -> Option<u32> {
    (raw.is_finite() && raw >= 0.0 && raw <= f64::from(u32::MAX) && raw.fract() == 0.0).then_some(raw as u32)
}

fn read_u32_prop(obj: &JsValue, key: &JsValue, key_name: &str, index: u32, label: &str) -> Result<u32, JsError> {
    let raw = Reflect::get(obj, key)
        .map_err(|_| JsError::new(&format!("{label}[{index}].{key_name} is missing")))?
        .as_f64()
        .ok_or_else(|| JsError::new(&format!("{label}[{index}].{key_name} must be a number")))?;
    parse_u32_f64(raw).ok_or_else(|| {
        JsError::new(&format!(
            "{label}[{index}].{key_name} must be a non-negative 32-bit integer"
        ))
    })
}

fn tokens_from_js(array: &Array, label: &str) -> Result<Vec<Token>, JsError> {
    if !Array::is_array(array) {
        return Err(JsError::new(&format!("{label} must be an Array")));
    }
    let len = array.length();
    let mut out = Vec::with_capacity((len as usize).min(4096));
    JS_KEYS.with(|keys| {
        for index in 0..len {
            let item = array.get(index);
            if !item.is_object() || item.is_null() {
                return Err(JsError::new(&format!("{label}[{index}] must be a Token object")));
            }
            let text = Reflect::get(&item, &keys.text)
                .map_err(|_| JsError::new(&format!("{label}[{index}].text is missing")))?
                .as_string()
                .ok_or_else(|| JsError::new(&format!("{label}[{index}].text must be a string")))?;
            let start = read_u32_prop(&item, &keys.start, "start", index, label)?;
            let len = read_u32_prop(&item, &keys.len, "len", index, label)?;
            out.push(Token { text, start, len });
        }
        Ok(out)
    })
}

/// Tokenizes `text` according to `algorithm`.
///
/// # Errors
/// Returns a JS error if `algorithm` is invalid, lacks compiled tokenizer support, or misses a dictionary.
#[wasm_bindgen(js_name = tokenize, unchecked_return_type = "Token[]")]
pub fn tokenize(text: &str, algorithm: WasmAlgorithm, case_sensitive: bool) -> Result<Array, JsError> {
    let alg = to_algorithm(algorithm);
    let tokens =
        language_tokenizer::tokenize(text, alg, case_sensitive).map_err(|err| JsError::new(&err.to_string()))?;
    Ok(tokens.iter().map(js_token_from_rust).collect())
}

/// A token array copied into Wasm memory once, to search it for many needles without copying it on every call.
#[wasm_bindgen(js_name = Haystack)]
pub struct WasmHaystack {
    tokens: Vec<Token>,
}

#[wasm_bindgen(js_class = Haystack)]
impl WasmHaystack {
    /// Copies `tokens`.
    ///
    /// # Errors
    /// Returns a JS error if the token array is malformed.
    #[wasm_bindgen(constructor)]
    pub fn new(#[wasm_bindgen(unchecked_param_type = "Token[]")] tokens: &Array) -> Result<Self, JsError> {
        Ok(Self {
            tokens: tokens_from_js(tokens, "haystack")?,
        })
    }

    /// Finds the first match of `needle` tokens in this haystack, or returns `undefined` if none match.
    ///
    /// # Errors
    /// Returns a JS error if the needle array is malformed.
    #[wasm_bindgen(js_name = findMatch, unchecked_return_type = "MatchResult | undefined")]
    pub fn find_match(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Token[]")] needle: &Array,
        algorithm: WasmAlgorithm,
        mode: &WasmMatchMode,
        permissive: bool,
    ) -> Result<JsValue, JsError> {
        let ndl = tokens_from_js(needle, "needle")?;
        Ok(
            language_tokenizer::find_match(&self.tokens, &ndl, to_algorithm(algorithm), mode.inner, permissive)
                .map_or(JsValue::UNDEFINED, |matched| JsValue::from(js_match_from_rust(matched))),
        )
    }

    /// Finds all matches of `needle` tokens in this haystack, in haystack order.
    ///
    /// # Errors
    /// Returns a JS error if the needle array is malformed.
    #[wasm_bindgen(js_name = findAllMatches, unchecked_return_type = "MatchResult[]")]
    pub fn find_all_matches(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Token[]")] needle: &Array,
        algorithm: WasmAlgorithm,
        mode: &WasmMatchMode,
        permissive: bool,
    ) -> Result<Array, JsError> {
        let ndl = tokens_from_js(needle, "needle")?;
        Ok(
            language_tokenizer::find_all_matches(&self.tokens, &ndl, to_algorithm(algorithm), mode.inner, permissive)
                .into_iter()
                .map(js_match_from_rust)
                .collect(),
        )
    }
}

/// Finds the first match of `needle` tokens within `haystack` tokens, or returns `undefined` if none match.
/// To search one haystack for many needles, use [`WasmHaystack`].
///
/// # Errors
/// Returns a JS error if either token array is malformed.
#[wasm_bindgen(js_name = findMatch, unchecked_return_type = "MatchResult | undefined")]
pub fn find_match(
    #[wasm_bindgen(unchecked_param_type = "Token[]")] haystack: &Array,
    #[wasm_bindgen(unchecked_param_type = "Token[]")] needle: &Array,
    algorithm: WasmAlgorithm,
    mode: &WasmMatchMode,
    permissive: bool,
) -> Result<JsValue, JsError> {
    WasmHaystack::new(haystack)?.find_match(needle, algorithm, mode, permissive)
}

/// Finds all matches of `needle` tokens within `haystack` tokens, in haystack order.
///
/// # Errors
/// Returns a JS error if either token array is malformed.
#[wasm_bindgen(js_name = findAllMatches, unchecked_return_type = "MatchResult[]")]
pub fn find_all_matches(
    #[wasm_bindgen(unchecked_param_type = "Token[]")] haystack: &Array,
    #[wasm_bindgen(unchecked_param_type = "Token[]")] needle: &Array,
    algorithm: WasmAlgorithm,
    mode: &WasmMatchMode,
    permissive: bool,
) -> Result<Array, JsError> {
    WasmHaystack::new(haystack)?.find_all_matches(needle, algorithm, mode, permissive)
}

/// Returns the canonical ASCII name of `algorithm`.
#[wasm_bindgen(js_name = algorithmName)]
#[must_use]
pub fn algorithm_name(algorithm: WasmAlgorithm) -> String {
    to_algorithm(algorithm).name().to_owned()
}

/// Parses an algorithm name case-insensitively (e.g. `"english"`, `"EarlyModernEnglish"`).
///
/// # Errors
/// Returns a JS error if `name` does not match any supported algorithm.
#[wasm_bindgen(js_name = algorithmFromName)]
pub fn algorithm_from_name(name: &str) -> Result<WasmAlgorithm, JsError> {
    Algorithm::from_name(name)
        .map(|alg| {
            // SAFETY: `WasmAlgorithm` is `#[repr(i8)]` with the same `-1..=45` discriminants as `Algorithm`.
            unsafe { std::mem::transmute::<i8, WasmAlgorithm>(alg as i8) }
        })
        .ok_or_else(|| JsError::new(&format!("unknown algorithm name: {}", preview_for_error(name))))
}

/// Returns `true` if `algorithm` uses a Snowball stemmer.
#[wasm_bindgen(js_name = isSnowballAlgorithm)]
#[must_use]
pub fn is_snowball_algorithm(algorithm: WasmAlgorithm) -> bool {
    to_algorithm(algorithm).is_snowball()
}

/// Returns `true` if `algorithm` is Japanese, Chinese, or Korean.
#[wasm_bindgen(js_name = isCjkAlgorithm)]
#[must_use]
pub fn is_cjk_algorithm(algorithm: WasmAlgorithm) -> bool {
    to_algorithm(algorithm).is_cjk()
}

/// Returns `true` if `algorithm` is a Southeast Asian language.
#[wasm_bindgen(js_name = isSoutheastAsianAlgorithm)]
#[must_use]
pub fn is_southeast_asian_algorithm(algorithm: WasmAlgorithm) -> bool {
    to_algorithm(algorithm).is_southeast_asian()
}

/// Counts the words, characters, sentences and paragraphs of `text`, split by `algorithm`.
///
/// # Errors
/// Returns a JS error if the `count` feature, or the backend `algorithm` and `cjkMode` need, is not compiled in, or
/// a dictionary is missing.
#[wasm_bindgen(js_name = count, unchecked_return_type = "Counts")]
#[allow(clippy::cast_precision_loss)] // A count of a string that fits in wasm memory is far below 2^53.
pub fn count(text: &str, algorithm: WasmAlgorithm, cjk_mode: WasmCjkMode) -> Result<Object, JsError> {
    #[cfg(feature = "count")]
    {
        let counts = language_tokenizer::count(
            text,
            to_algorithm(algorithm),
            match cjk_mode {
                WasmCjkMode::Office => language_tokenizer::CjkMode::Office,
                WasmCjkMode::Dictionary => language_tokenizer::CjkMode::Dictionary,
            },
        )
        .map_err(|err| JsError::new(&err.to_string()))?;

        let obj = Object::new();
        for (key, value) in [
            ("words", counts.words),
            ("chars", counts.chars),
            ("charsNoSpaces", counts.chars_no_spaces),
            ("sentences", counts.sentences),
            ("paragraphs", counts.paragraphs),
        ] {
            let _ = Reflect::set(&obj, &JsValue::from_str(key), &JsValue::from_f64(value as f64));
        }
        Ok(obj)
    }
    #[cfg(not(feature = "count"))]
    {
        let _ = (text, cjk_mode);
        Err(JsError::new(
            &language_tokenizer::Error::NoTokenizer(to_algorithm(algorithm)).to_string(),
        ))
    }
}

/// Selects which embedded Japanese dictionary to fall back to.
///
/// Returns `true` if applied, or `false` if the Japanese dictionary is already loaded or `japanese-lindera` is not
/// compiled in.
#[wasm_bindgen(js_name = setJapaneseEmbeddedDictionary)]
#[must_use]
pub fn set_japanese_embedded_dictionary(kind: WasmJapaneseDictionaryKind) -> bool {
    language_tokenizer::set_japanese_embedded_dictionary(match kind {
        WasmJapaneseDictionaryKind::Ipadic => JapaneseDictionaryKind::Ipadic,
        WasmJapaneseDictionaryKind::IpadicNeologd => JapaneseDictionaryKind::IpadicNeologd,
        WasmJapaneseDictionaryKind::Unidic => JapaneseDictionaryKind::Unidic,
    })
}

/// Sets or clears (`bundle` is `undefined` / `null`) a zipped Lindera dictionary bundle for `algorithm` in memory.
///
/// Returns `true` if applied, or `false` if `algorithm` has no Lindera backend, its dictionary is already loaded, or
/// `lindera-bundle` is not compiled in.
///
/// # Errors
/// Returns a JS error if `bundle` is not a valid Lindera dictionary zip archive.
#[wasm_bindgen(js_name = setDictionaryBundle)]
#[allow(clippy::needless_pass_by_value)]
pub fn set_dictionary_bundle(algorithm: WasmAlgorithm, bundle: Option<Vec<u8>>) -> Result<bool, JsError> {
    language_tokenizer::set_dictionary_bundle(to_algorithm(algorithm), bundle.as_deref())
        .map_err(|err| JsError::new(&err.to_string()))
}

#[cfg(test)]
mod tests;
