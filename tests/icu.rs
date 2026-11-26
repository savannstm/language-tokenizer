#![cfg(any(
    feature = "southeast-asian",
    all(feature = "chinese-icu", not(feature = "chinese-lindera"))
))]

use language_tokenizer::{Algorithm, tokenize};

fn assert_tokens(text: &str, algorithm: Algorithm, expected: &[(&str, u32, u32)]) {
    let tokens = tokenize(text, algorithm, false).unwrap();
    let actual: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();

    assert_eq!(actual, expected);
}

#[cfg(feature = "southeast-asian")]
#[test]
fn thai_tokens_skip_spaces_and_keep_char_positions() {
    assert_tokens("สวัสดี ครับ!", Algorithm::Thai, &[("สวัสดี", 0, 6), ("ครับ", 7, 4)]);
}

#[cfg(all(feature = "chinese-icu", not(feature = "chinese-lindera")))]
#[test]
fn chinese_tokens_skip_punctuation_and_keep_char_positions() {
    assert_tokens("你好, 世界。", Algorithm::Chinese, &[("你好", 0, 2), ("世界", 4, 2)]);
}
