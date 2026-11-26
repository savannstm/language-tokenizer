#![cfg(feature = "japanese-lindera")]

use language_tokenizer::{Algorithm, Error, set_dictionary_path, tokenize};
use std::path::PathBuf;

// Dictionary paths are process-global, so every test in this binary uses its own language.

/// The error must name the exact directory that was set.
fn assert_loads_from(algorithm: Algorithm, text: &str, path: &str) {
    let result = tokenize(text, algorithm, false);

    assert!(
        matches!(&result, Err(Error::NoDictionary(failed, cause)) if *failed == algorithm && cause.contains(path)),
        "{result:?}"
    );
}

#[test]
fn missing_japanese_path_is_no_dictionary() {
    let path = "/nonexistent/a#b";

    // `None` neither sets nor clears a path, and only the first path counts.
    assert!(!set_dictionary_path(Algorithm::Japanese, None));
    assert!(set_dictionary_path(Algorithm::Japanese, Some(PathBuf::from(path))));
    assert!(!set_dictionary_path(Algorithm::Japanese, Some(PathBuf::from("/other"))));
    assert!(!set_dictionary_path(Algorithm::Japanese, None));

    assert_loads_from(Algorithm::Japanese, "日本語", path);
}

#[cfg(feature = "chinese-lindera")]
#[test]
fn relative_chinese_path_is_kept() {
    let path = "nonexistent-relative/dictionary";
    set_dictionary_path(Algorithm::Chinese, Some(PathBuf::from(path)));

    assert_loads_from(Algorithm::Chinese, "中文", path);
}

#[cfg(feature = "korean-lindera")]
#[test]
fn percent_in_korean_path_is_kept() {
    let path = "/nonexistent/a%41";
    set_dictionary_path(Algorithm::Korean, Some(PathBuf::from(path)));

    assert_loads_from(Algorithm::Korean, "한국어", path);
}

#[cfg(feature = "snowball")]
#[test]
fn path_for_non_lindera_algorithm_is_ignored() {
    let missing = PathBuf::from("/nonexistent/language-tokenizer-dictionary");
    assert!(!set_dictionary_path(Algorithm::English, Some(missing)));

    assert_eq!(tokenize("cats", Algorithm::English, false).unwrap()[0].text, "cat");
}
