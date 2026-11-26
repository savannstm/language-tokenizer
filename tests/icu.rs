#![cfg(any(
    feature = "southeast-asian",
    all(feature = "chinese-icu", not(feature = "chinese-lindera")),
    all(feature = "japanese-icu", not(feature = "japanese-lindera"))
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

#[cfg(feature = "southeast-asian")]
#[test]
fn underscores_are_not_words() {
    assert_tokens("_ __ \u{203f} a_b", Algorithm::Thai, &[("a_b", 7, 3)]);
}

#[cfg(feature = "southeast-asian")]
#[test]
fn decomposed_thai_and_lao_am_is_composed() {
    // `กำลัง` and `น้ำ`, with `am` written as nikhahit and `aa`.
    assert_tokens(
        "\u{e01}\u{e4d}\u{e32}\u{e25}\u{e31}\u{e07} \u{e19}\u{e4d}\u{e49}\u{e32}",
        Algorithm::Thai,
        &[
            ("\u{e01}\u{e33}\u{e25}\u{e31}\u{e07}", 0, 6),
            ("\u{e19}\u{e49}\u{e33}", 7, 4),
        ],
    );
    assert_tokens(
        "\u{e99}\u{ecd}\u{ec9}\u{eb2}",
        Algorithm::Lao,
        &[("\u{e99}\u{ec9}\u{eb3}", 0, 4)],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn chinese_inside_thai_text_is_segmented() {
    assert_tokens(
        "ครับ 我们喜欢",
        Algorithm::Thai,
        &[("ครับ", 0, 4), ("我们", 5, 2), ("喜欢", 7, 2)],
    );
}

#[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
#[test]
fn japanese_widths_are_normalized_and_keep_original_positions() {
    // Half-width `ガ` is two characters, `か` with a separate voicing mark too.
    assert_tokens(
        "ＡＢＣ、ｶﾞｽ か\u{3099}",
        Algorithm::Japanese,
        &[("ABC", 0, 3), ("ガス", 4, 3), ("が", 8, 2)],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn splits_inside_an_unchanged_grapheme_keep_exact_positions() {
    // A stray nikhahit forces normalization, and the segmenter splits it off its Latin base.
    assert_tokens("AN\u{e4d}", Algorithm::Thai, &[("AN", 0, 2), ("\u{e4d}", 2, 1)]);
}

#[cfg(feature = "southeast-asian")]
#[test]
fn standalone_decomposed_am_keeps_nikhahit_position_and_script() {
    assert_tokens("\u{e4d}\u{e32}", Algorithm::Thai, &[("\u{e33}", 0, 2)]);
    assert_tokens("a \u{e4d}\u{e32}", Algorithm::Thai, &[("a", 0, 1), ("\u{e33}", 2, 2)]);
    assert_tokens(" \u{e4d}\u{e49}\u{e32}", Algorithm::Thai, &[("\u{e49}\u{e33}", 1, 3)]);
    assert_tokens("\u{ecd}\u{eb2}", Algorithm::Lao, &[("\u{eb3}", 0, 2)]);
    // A Lao tone mark between Thai nikhahit and Thai `aa` is not a Thai `am`.
    assert_tokens(
        "\u{e4d}\u{ec8}\u{e32}",
        Algorithm::Thai,
        &[("\u{e4d}", 0, 1), ("\u{e32}", 2, 1)],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn burmese_and_khmer_drop_punctuation_and_segment_words() {
    assert_tokens(
        "ကျေးဇူးတင်ပါတယ်။",
        Algorithm::Burmese,
        &[("ကျေးဇူးတင်", 0, 10), ("ပါ", 10, 2), ("တယ်", 12, 3)],
    );
    assert_tokens("សូមអរគុណ។", Algorithm::Khmer, &[("សូម", 0, 3), ("អរគុណ", 3, 5)]);
}

#[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
#[test]
fn halfwidth_hangul_composes_across_graphemes() {
    assert_tokens("\u{ffa1}\u{ffc2}", Algorithm::Japanese, &[("가", 0, 2)]);
}
