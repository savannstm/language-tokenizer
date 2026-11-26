#![cfg(any(
    feature = "japanese-lindera-embed-ipadic",
    feature = "chinese-lindera-embed",
    feature = "korean-lindera-embed"
))]

use language_tokenizer::{Algorithm, tokenize};

// Dictionary settings are process-global, so every test in this binary uses its own language.

fn assert_tokens(text: &str, algorithm: Algorithm, expected: &[(&str, u32, u32)]) {
    let tokens = tokenize(text, algorithm, false).unwrap();
    let actual: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();

    assert_eq!(actual, expected);
}

#[cfg(feature = "japanese-lindera-embed-ipadic")]
#[test]
fn japanese_recovers_from_a_wrong_path_and_drops_punctuation() {
    use language_tokenizer::{JapaneseDictionaryKind, set_dictionary_path, set_japanese_embedded_dictionary};

    assert!(set_dictionary_path(Algorithm::Japanese, Some("/nonexistent".into())));
    assert!(tokenize("東京", Algorithm::Japanese, false).is_err());
    assert!(set_dictionary_path(Algorithm::Japanese, None));
    assert!(set_japanese_embedded_dictionary(JapaneseDictionaryKind::Ipadic));

    assert_tokens(
        "東京、大阪。\r\n\u{3000}ＡＢＣ ｶﾞｽ！",
        Algorithm::Japanese,
        &[("東京", 0, 2), ("大阪", 3, 2), ("ABC", 9, 3), ("ガス", 13, 3)],
    );
    // Inflected words take their base form and keep their own positions.
    assert_tokens(
        "飲んだ。高かった",
        Algorithm::Japanese,
        &[("飲む", 0, 2), ("だ", 2, 1), ("高い", 4, 3), ("た", 7, 1)],
    );
}

#[cfg(feature = "chinese-lindera-embed")]
#[test]
fn chinese_drops_punctuation_and_keeps_char_positions() {
    assert_tokens(
        "北京，天安门。\r\n\u{3000}ＡＢＣ",
        Algorithm::Chinese,
        &[("北京", 0, 2), ("天安门", 3, 3), ("ABC", 10, 3)],
    );
}

#[cfg(feature = "korean-lindera-embed")]
#[test]
fn korean_drops_punctuation_and_composes_jamo() {
    // The second `한국` is written as six separate jamo, followed by half-width `가`.
    assert_tokens(
        "학교에, 갔다.\r\n\u{1112}\u{1161}\u{11ab}\u{1100}\u{116e}\u{11a8} \u{ffa1}\u{ffc2}",
        Algorithm::Korean,
        &[
            ("학교", 0, 2),
            ("에", 2, 1),
            ("갔", 5, 1),
            ("다", 6, 1),
            ("한국", 10, 6),
            ("가", 17, 2),
        ],
    );
}
