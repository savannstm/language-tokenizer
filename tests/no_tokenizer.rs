use language_tokenizer::{Algorithm, Error, tokenize};

#[test]
fn none_algorithm_is_no_tokenizer() {
    for case_sensitive in [false, true] {
        assert!(matches!(
            tokenize("text", Algorithm::None, case_sensitive),
            Err(Error::NoTokenizer(Algorithm::None))
        ));
    }
}

#[cfg(not(feature = "snowball"))]
#[test]
fn english_without_snowball_is_no_tokenizer() {
    assert!(matches!(
        tokenize("text", Algorithm::English, false),
        Err(Error::NoTokenizer(Algorithm::English))
    ));
}

#[cfg(not(any(feature = "japanese-lindera", feature = "japanese-icu")))]
#[test]
fn japanese_without_backend_is_no_tokenizer() {
    assert!(matches!(
        tokenize("テキスト", Algorithm::Japanese, false),
        Err(Error::NoTokenizer(Algorithm::Japanese))
    ));
}

#[cfg(not(feature = "southeast-asian"))]
#[test]
fn thai_without_southeast_asian_is_no_tokenizer() {
    assert!(matches!(
        tokenize("ข้อความ", Algorithm::Thai, false),
        Err(Error::NoTokenizer(Algorithm::Thai))
    ));
}
