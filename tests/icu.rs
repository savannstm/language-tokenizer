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

#[cfg(all(feature = "chinese-icu", not(feature = "chinese-lindera")))]
#[test]
fn a_normalized_mark_after_a_space_keeps_the_space_out_of_its_span() {
    // `ำ` normalizes into two characters, so it is taken with the whole grapheme, which has the space before it.
    assert_tokens(
        "中 \u{e33}",
        Algorithm::Chinese,
        &[("中", 0, 1), ("\u{e4d}", 2, 1), ("า", 2, 1)],
    );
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
        &[("abc", 0, 3), ("ガス", 4, 3), ("が", 8, 2)],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn width_forms_fold_and_latin_case_follows_the_flag() {
    assert_tokens(
        "１０ ＡＢＣ か\u{ff9e}",
        Algorithm::Thai,
        &[("10", 0, 2), ("abc", 3, 3), ("が", 7, 2)],
    );
    assert_tokens("ǅ", Algorithm::Thai, &[("ǆ", 0, 1)]);
    assert_tokens("İSTANBUL", Algorithm::Thai, &[("istanbul", 0, 8)]);
    assert_eq!(tokenize("ＡＢＣ", Algorithm::Thai, true).unwrap(), ["ABC"]);
}

#[cfg(feature = "southeast-asian")]
#[test]
fn lao_sentence_is_segmented_into_words() {
    assert_tokens(
        "ສະບາຍດີ ພາສາລາວ",
        Algorithm::Lao,
        &[("ສະບາຍດ\u{eb5}", 0, 7), ("ພາສາ", 8, 4), ("ລາວ", 12, 3)],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn splits_inside_an_unchanged_grapheme_keep_exact_positions() {
    // A stray nikhahit forces normalization, and the segmenter splits it off its Latin base.
    assert_tokens("AN\u{e4d}", Algorithm::Thai, &[("an", 0, 2), ("\u{e4d}", 2, 1)]);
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
    assert_tokens("\u{ffa1}", Algorithm::Japanese, &[("\u{1100}", 0, 1)]);
}

#[test]
fn empty_whitespace_and_punctuation_only_produce_no_tokens() {
    let inputs = [
        "",
        "   \t\n\r\u{3000}",
        "!@#$%^&*()_+-=[]{}|;':\",./<>?—–‘’“”«»、。「」『』【】・๏๚๛။၊។៕៖",
    ];
    let algorithms = [
        #[cfg(feature = "southeast-asian")]
        Algorithm::Thai,
        #[cfg(feature = "southeast-asian")]
        Algorithm::Burmese,
        #[cfg(feature = "southeast-asian")]
        Algorithm::Lao,
        #[cfg(feature = "southeast-asian")]
        Algorithm::Khmer,
        #[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
        Algorithm::Japanese,
        #[cfg(all(feature = "chinese-icu", not(feature = "chinese-lindera")))]
        Algorithm::Chinese,
    ];

    for algorithm in algorithms {
        for input in inputs {
            for case_sensitive in [false, true] {
                assert!(
                    tokenize(input, algorithm, case_sensitive).unwrap().is_empty(),
                    "{algorithm} {input:?}"
                );
            }
        }
    }
}

#[cfg(feature = "southeast-asian")]
#[test]
fn thai_punctuation_and_zwj_emoji_offsets() {
    assert_tokens(
        "ฯ ๆ ๏ ๚ ๛ 🦀สวัสดี",
        Algorithm::Thai,
        &[("ฯ", 0, 1), ("ๆ", 2, 1), ("สว\u{e31}สด\u{e35}", 11, 6)],
    );
    assert_tokens(
        "👨\u{200d}👩\u{200d}👧ＡＢＣ สวัสดี ครับ!",
        Algorithm::Thai,
        &[("abc", 5, 3), ("สว\u{e31}สด\u{e35}", 9, 6), ("คร\u{e31}บ", 16, 4)],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn burmese_punctuation_and_offsets() {
    assert_tokens(
        "မင်္ဂလာပါ။ ကျေးဇူးတင်ပါတယ်၊",
        Algorithm::Burmese,
        &[
            ("မင\u{103a}\u{1039}ဂလာ", 0, 7),
            ("ပါ", 7, 2),
            ("ကျေးဇ\u{1030}းတင\u{103a}", 11, 10),
            ("ပါ", 21, 2),
            ("တယ\u{103a}", 23, 3),
        ],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn khmer_punctuation_and_offsets() {
    assert_tokens(
        "សួស្តី។ អរគុណ៖ ៗ",
        Algorithm::Khmer,
        &[
            ("ស\u{17bd}ស\u{17d2}ត\u{17b8}", 0, 6),
            ("អរគ\u{17bb}ណ", 8, 5),
            ("ៗ", 15, 1),
        ],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn lao_punctuation_and_offsets() {
    assert_tokens(
        "ສະບາຍດີ! ຂອບໃຈ.",
        Algorithm::Lao,
        &[("ສະບາຍດ\u{eb5}", 0, 7), ("ຂອບໃຈ", 9, 5)],
    );
}

#[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
#[test]
fn japanese_icu_punctuation_ligatures_and_zwj_offsets() {
    assert_tokens(
        "👨\u{200d}👩\u{200d}👧ＡＢＣ「東京」",
        Algorithm::Japanese,
        &[("abc", 5, 3), ("東京", 9, 2)],
    );
    assert_tokens(
        "㍿東京、ニューヨーク・タイムズ 人々 日々 コーヒー",
        Algorithm::Japanese,
        &[
            ("株式会社", 0, 1),
            ("東京", 1, 2),
            ("ニューヨーク", 4, 6),
            ("タイムズ", 11, 4),
            ("人々", 16, 2),
            ("日々", 19, 2),
            ("コーヒー", 22, 4),
        ],
    );
}

#[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
#[test]
fn japanese_icu_case_is_kept_with_offsets() {
    let cased: Vec<_> = tokenize("RustとTypeScriptで開発", Algorithm::Japanese, true)
        .unwrap()
        .into_iter()
        .map(|t| (t.text, t.start, t.len))
        .collect();
    assert_eq!(
        cased,
        [
            ("Rust".to_owned(), 0, 4),
            ("と".to_owned(), 4, 1),
            ("TypeScript".to_owned(), 5, 10),
            ("で".to_owned(), 15, 1),
            ("開発".to_owned(), 16, 2),
        ]
    );
}

#[cfg(all(feature = "chinese-icu", not(feature = "chinese-lindera")))]
#[test]
fn chinese_icu_mixed_digits_case_and_emoji_offsets() {
    assert_tokens(
        "🦀我在2026年学习Rust！",
        Algorithm::Chinese,
        &[
            ("我在", 1, 2),
            ("2026", 3, 4),
            ("年", 7, 1),
            ("学习", 8, 2),
            ("rust", 10, 4),
        ],
    );
    let cased: Vec<_> = tokenize("学习Rust", Algorithm::Chinese, true)
        .unwrap()
        .into_iter()
        .map(|t| t.text)
        .collect();
    assert_eq!(cased, ["学习", "Rust"]);
}

#[cfg(feature = "southeast-asian")]
#[test]
fn icu_normalizes_typographic_apostrophes_to_ascii_for_matching() {
    let haystack = tokenize("ครับ don\u{2019}t don\u{2018}t don\u{02bc}t", Algorithm::Thai, false).unwrap();
    let needle = tokenize("don't", Algorithm::Thai, false).unwrap();
    let matches = language_tokenizer::find_all_matches(
        &haystack,
        &needle,
        Algorithm::Thai,
        language_tokenizer::MatchMode::Exact,
        false,
    );
    assert_eq!(matches.len(), 3);
}

#[cfg(feature = "southeast-asian")]
#[test]
fn thai_is_segmented_at_dictionary_words() {
    assert_tokens(
        "ฉันชอบมาก กรุงเทพมหานคร เชียงใหม่",
        Algorithm::Thai,
        &[
            ("ฉัน", 0, 3),
            ("ชอบ", 3, 3),
            ("มาก", 6, 3),
            ("กรุงเทพมหานคร", 10, 13),
            ("เชียงใหม่", 24, 9),
        ],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn words_ending_in_a_combining_mark_are_kept() {
    assert_tokens(
        "x किताबें q\u{303} y",
        Algorithm::Thai,
        &[("x", 0, 1), ("किताबें", 2, 7), ("q\u{303}", 10, 2), ("y", 13, 1)],
    );
}

#[cfg(feature = "southeast-asian")]
#[test]
fn spaces_around_combining_marks_and_modifier_letters_are_outside_words() {
    // A mark sticks to the space before it, and U+202F joins the words around it.
    assert_tokens(
        "a \u{345}b",
        Algorithm::Thai,
        &[("a", 0, 1), ("\u{345}", 2, 1), ("b", 3, 1)],
    );
    assert_tokens("a\u{202f}b", Algorithm::Thai, &[("a", 0, 1), ("b", 2, 1)]);
    // `ʼ` is a letter until it is written as an apostrophe.
    assert_tokens("\u{2bc} don\u{2bc}t", Algorithm::Thai, &[("don't", 2, 5)]);
}
