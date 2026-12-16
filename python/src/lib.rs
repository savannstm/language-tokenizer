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
    let algorithm = algorithm(py, value)?;
    if kind != 0 && (!threshold.is_finite() || !(0.0..=1.0).contains(&threshold)) {
        return Err(PyValueError::new_err("threshold must be a finite number in [0, 1]"));
    }
    let mode = match kind {
        0 => core::MatchMode::Exact,
        1 => core::MatchMode::Fuzzy { threshold },
        2 => core::MatchMode::Both { threshold },
        _ => return Err(PyValueError::new_err("invalid match mode")),
    };
    let haystack = extract_tokens(py, haystack)?;
    let needle = extract_tokens(py, needle)?;
    Ok(py.detach(|| {
        if all {
            core::find_all_matches(&haystack, &needle, algorithm, mode, permissive)
                .into_iter()
                .map(matched)
                .collect()
        } else {
            core::find_match(&haystack, &needle, algorithm, mode, permissive)
                .into_iter()
                .map(matched)
                .collect()
        }
    }))
}

#[pyfunction]
#[pyo3(signature = (value, path))]
fn set_dictionary_path(py: Python<'_>, value: i8, path: Option<PathBuf>) -> PyResult<bool> {
    let algorithm = algorithm(py, value)?;
    #[cfg(any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    ))]
    return Ok(py.detach(|| core::set_dictionary_path(algorithm, path)));
    #[cfg(not(any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    )))]
    Ok(false)
}

#[pyfunction]
#[pyo3(signature = (value, bundle))]
fn set_dictionary_bundle(py: Python<'_>, value: i8, bundle: Option<&Bound<'_, PyBytes>>) -> PyResult<bool> {
    let algorithm = algorithm(py, value)?;
    #[cfg(all(
        feature = "lindera-bundle",
        any(
            feature = "japanese-lindera",
            feature = "chinese-lindera",
            feature = "korean-lindera"
        )
    ))]
    {
        let bytes = bundle.map(pyo3::types::PyBytesMethods::as_bytes);
        py.detach(|| core::set_dictionary_bundle(algorithm, bytes))
            .map_err(|error| error_into_python(py, error))
    }
    #[cfg(not(all(
        feature = "lindera-bundle",
        any(
            feature = "japanese-lindera",
            feature = "chinese-lindera",
            feature = "korean-lindera"
        )
    )))]
    Ok(false)
}

#[pyfunction]
fn set_japanese_embedded_dictionary(py: Python<'_>, kind: u8) -> PyResult<bool> {
    if kind > 2 {
        return Err(PyValueError::new_err("invalid Japanese dictionary kind"));
    }
    #[cfg(feature = "japanese-lindera")]
    {
        let kind = match kind {
            0 => core::JapaneseDictionaryKind::Ipadic,
            1 => core::JapaneseDictionaryKind::IpadicNeologd,
            _ => core::JapaneseDictionaryKind::Unidic,
        };
        Ok(py.detach(|| core::set_japanese_embedded_dictionary(kind)))
    }
    #[cfg(not(feature = "japanese-lindera"))]
    Ok(false)
}

#[pymodule(name = "_native")]
fn native(py: Python<'_>, module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add("TokenizerError", py.get_type::<TokenizerError>())?;
    module.add("NoTokenizerError", py.get_type::<NoTokenizerError>())?;
    module.add("NoDictionaryError", py.get_type::<NoDictionaryError>())?;
    module.add("UnknownAlgorithm", py.get_type::<UnknownAlgorithm>())?;
    module.add_function(wrap_pyfunction!(algorithms, module)?)?;
    module.add_function(wrap_pyfunction!(tokenize, module)?)?;
    module.add_function(wrap_pyfunction!(find_matches, module)?)?;
    module.add_function(wrap_pyfunction!(set_dictionary_path, module)?)?;
    module.add_function(wrap_pyfunction!(set_dictionary_bundle, module)?)?;
    module.add_function(wrap_pyfunction!(set_japanese_embedded_dictionary, module)?)?;
    Ok(())
}
