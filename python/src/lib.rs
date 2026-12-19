//! Tokenize text and locate matching spans in the original string.
//!
//! ```python
//! from language_tokenizer import Algorithm, tokenize
//! words = tokenize("running foxes", Algorithm.ENGLISH, False)
//! print([word.text for word in words])
//! ```

use language_tokenizer_core as core;
use pyo3::exceptions::{PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyModule};
use std::path::PathBuf;

pyo3::create_exception!(_native, TokenizerError, PyException);
pyo3::create_exception!(_native, NoTokenizerError, TokenizerError);
pyo3::create_exception!(_native, NoDictionaryError, TokenizerError);
pyo3::create_exception!(_native, UnknownAlgorithm, PyValueError);

type TokenData = (String, u32, u32);
type MatchData = (u32, u32, Option<f64>);

fn algorithm(py: Python<'_>, value: i8) -> PyResult<core::Algorithm> {
    core::Algorithm::try_from(value).map_err(|error| {
        let err = UnknownAlgorithm::new_err(error.to_string());
        let _ = err.value(py).setattr("value", value);
        err
    })
}

fn error_into_python(py: Python<'_>, error: core::Error) -> PyErr {
    let error_py = match &error {
        core::Error::NoTokenizer(_) => NoTokenizerError::new_err(error.to_string()),
        core::Error::NoDictionary(_, _) => NoDictionaryError::new_err(error.to_string()),
        _ => TokenizerError::new_err(error.to_string()),
    };
    let value = error_py.value(py);
    match error {
        core::Error::NoTokenizer(algorithm) => {
            let _ = value.setattr("algorithm", i8::from(algorithm));
        }
        core::Error::NoDictionary(algorithm, cause) => {
            let _ = value.setattr("algorithm", i8::from(algorithm));
            let _ = value.setattr("cause", cause);
        }
        _ => {}
    }
    error_py
}

fn extract_tokens(py: Python<'_>, seq: &Bound<'_, PyAny>) -> PyResult<Vec<core::Token>> {
    let iter = seq.try_iter()?;
    let mut out = Vec::with_capacity(seq.len().unwrap_or(0));
    let k_text = pyo3::intern!(py, "text");
    let k_start = pyo3::intern!(py, "start");
    let k_len = pyo3::intern!(py, "len");
    for item in iter {
        let item = item?;
        out.push(core::Token {
            text: item.getattr(k_text)?.extract()?,
            start: item.getattr(k_start)?.extract()?,
            len: item.getattr(k_len)?.extract()?,
        });
    }
    Ok(out)
}

const fn matched(result: core::MatchResult) -> MatchData {
    match result {
        core::MatchResult::Exact { offset, len } => (offset, len, None),
        core::MatchResult::Fuzzy { offset, len, score } => (offset, len, Some(score)),
    }
}

#[pyfunction]
fn algorithms() -> Vec<(i8, &'static str, bool, bool, bool)> {
    (-1..=core::Algorithm::LAST_DISCRIMINANT)
        .map(|value| {
            let algorithm = core::Algorithm::try_from(value).expect("public algorithm range is contiguous");
            (
                value,
                algorithm.name(),
                algorithm.is_snowball(),
                algorithm.is_cjk(),
                algorithm.is_southeast_asian(),
            )
        })
        .collect()
}

#[pyfunction]
fn tokenize(py: Python<'_>, text: &str, value: i8, case_sensitive: bool) -> PyResult<Vec<TokenData>> {
    let algorithm = algorithm(py, value)?;
    py.detach(|| core::tokenize(text, algorithm, case_sensitive))
        .map(|tokens| {
            tokens
                .into_iter()
                .map(|token| (token.text, token.start, token.len))
                .collect()
        })
        .map_err(|error| error_into_python(py, error))
}

type CountData = (usize, usize, usize, usize, usize);

#[pyfunction]
fn count(py: Python<'_>, text: &str, value: i8, dictionary: bool) -> PyResult<CountData> {
    let algorithm = algorithm(py, value)?;
    #[cfg(feature = "count")]
    {
        let mode = if dictionary {
            core::CjkMode::Dictionary
        } else {
            core::CjkMode::Office
        };
        py.detach(|| core::count(text, algorithm, mode))
            .map(|c| (c.words, c.chars, c.chars_no_spaces, c.sentences, c.paragraphs))
            .map_err(|error| error_into_python(py, error))
    }
    #[cfg(not(feature = "count"))]
    {
        let _ = (text, dictionary);
        Err(error_into_python(py, core::Error::NoTokenizer(algorithm)))
    }
}

/// Tokens copied out of Python once, to search them for many needles without copying them on every call.
#[pyclass(frozen, module = "language_tokenizer._native")]
struct Haystack {
    tokens: Vec<core::Token>,
}

#[pymethods]
impl Haystack {
    #[new]
    fn new(py: Python<'_>, tokens: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self {
            tokens: extract_tokens(py, tokens)?,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn find_matches(
        &self,
        py: Python<'_>,
        needle: &Bound<'_, PyAny>,
        value: i8,
        kind: u8,
        threshold: f64,
        permissive: bool,
        all: bool,
    ) -> PyResult<Vec<MatchData>> {
        search(py, &self.tokens, needle, value, kind, threshold, permissive, all)
    }
}

fn match_mode(kind: u8, threshold: f64) -> PyResult<core::MatchMode> {
    match kind {
        0 => Ok(core::MatchMode::Exact),
        1 => Ok(core::MatchMode::Fuzzy { threshold }),
        2 => Ok(core::MatchMode::Both { threshold }),
        _ => Err(PyValueError::new_err("invalid match mode")),
    }?
    .validate()
    .map_err(|error| PyValueError::new_err(error.to_string()))
}

/// Raises `ValueError` if `kind` and `threshold` don't make a valid match mode.
#[pyfunction]
fn check_match_mode(kind: u8, threshold: f64) -> PyResult<()> {
    match_mode(kind, threshold).map(drop)
}

#[allow(clippy::too_many_arguments)]
fn search(
    py: Python<'_>,
    haystack: &[core::Token],
    needle: &Bound<'_, PyAny>,
    value: i8,
    kind: u8,
    threshold: f64,
    permissive: bool,
    all: bool,
) -> PyResult<Vec<MatchData>> {
    let algorithm = algorithm(py, value)?;
    let mode = match_mode(kind, threshold)?;
    let needle = extract_tokens(py, needle)?;
    Ok(py.detach(|| {
        if all {
            core::find_all_matches(haystack, &needle, algorithm, mode, permissive)
                .into_iter()
                .map(matched)
                .collect()
        } else {
            core::find_match(haystack, &needle, algorithm, mode, permissive)
                .into_iter()
                .map(matched)
                .collect()
        }
    }))
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn find_matches(
    py: Python<'_>,
    haystack: &Bound<'_, PyAny>,
    needle: &Bound<'_, PyAny>,
    value: i8,
    kind: u8,
    threshold: f64,
    permissive: bool,
    all: bool,
) -> PyResult<Vec<MatchData>> {
    let haystack = extract_tokens(py, haystack)?;
    search(py, &haystack, needle, value, kind, threshold, permissive, all)
}

#[pyfunction]
#[pyo3(signature = (value, path))]
fn set_dictionary_path(py: Python<'_>, value: i8, path: Option<PathBuf>) -> PyResult<bool> {
    let algorithm = algorithm(py, value)?;
    Ok(py.detach(|| core::set_dictionary_path(algorithm, path)))
}

#[pyfunction]
#[pyo3(signature = (value, bundle))]
fn set_dictionary_bundle(py: Python<'_>, value: i8, bundle: Option<&Bound<'_, PyBytes>>) -> PyResult<bool> {
    let algorithm = algorithm(py, value)?;
    let bytes = bundle.map(pyo3::types::PyBytesMethods::as_bytes);
    py.detach(|| core::set_dictionary_bundle(algorithm, bytes))
        .map_err(|error| error_into_python(py, error))
}

#[pyfunction]
fn set_japanese_embedded_dictionary(py: Python<'_>, kind: u8) -> PyResult<bool> {
    let kind = match kind {
        0 => core::JapaneseDictionaryKind::Ipadic,
        1 => core::JapaneseDictionaryKind::IpadicNeologd,
        2 => core::JapaneseDictionaryKind::Unidic,
        _ => return Err(PyValueError::new_err("invalid Japanese dictionary kind")),
    };
    Ok(py.detach(|| core::set_japanese_embedded_dictionary(kind)))
}

#[pymodule(name = "_native")]
fn native(py: Python<'_>, module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add("TokenizerError", py.get_type::<TokenizerError>())?;
    module.add("NoTokenizerError", py.get_type::<NoTokenizerError>())?;
    module.add("NoDictionaryError", py.get_type::<NoDictionaryError>())?;
    module.add("UnknownAlgorithm", py.get_type::<UnknownAlgorithm>())?;
    module.add_class::<Haystack>()?;
    module.add_function(wrap_pyfunction!(algorithms, module)?)?;
    module.add_function(wrap_pyfunction!(tokenize, module)?)?;
    module.add_function(wrap_pyfunction!(count, module)?)?;
    module.add_function(wrap_pyfunction!(find_matches, module)?)?;
    module.add_function(wrap_pyfunction!(check_match_mode, module)?)?;
    module.add_function(wrap_pyfunction!(set_dictionary_path, module)?)?;
    module.add_function(wrap_pyfunction!(set_dictionary_bundle, module)?)?;
    module.add_function(wrap_pyfunction!(set_japanese_embedded_dictionary, module)?)?;
    Ok(())
}
