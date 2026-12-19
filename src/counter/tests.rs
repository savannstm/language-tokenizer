use super::*;

fn words(text: &str) -> usize {
    count(text, Algorithm::None, CjkMode::Office).unwrap().words
}

#[test]
fn apostrophe_words_are_one_word() {
    assert_eq!(words("l'homme don't dell'arte"), 3);
    assert_eq!(words("don\u{2019}t"), 1);
}

#[test]
fn spaces_separate_words() {
    assert_eq!(words("e-mail U.S.A. 555-1234 a/b"), 4);
    assert_eq!(words("  a\t\tb \n c  "), 3);
    assert_eq!(words(""), 0);
}

#[test]
fn symbols_count_as_words_like_in_office() {
    assert_eq!(words("& - ... 👍"), 4);
}

#[test]
fn office_counts_each_cjk_character() {
    assert_eq!(words("天安门。"), 4);
    assert_eq!(words("スマートフォン"), 7);
    assert_eq!(words("Rust言語"), 3);
    assert_eq!(words("ｶﾞｼﾞﾔ"), 3);
    assert_eq!(words("한국어 문장"), 2);
}

#[test]
fn characters_are_graphemes_without_line_breaks() {
    let counts = count("👨‍👩‍👧 hi\r\ne\u{301}", Algorithm::None, CjkMode::Office).unwrap();
    assert_eq!((counts.chars, counts.chars_no_spaces), (5, 4));
}

#[test]
fn paragraphs_skip_blank_lines() {
    let counts = count("a\r\nb\n\n \u{2029}c", Algorithm::None, CjkMode::Office).unwrap();
    assert_eq!(counts.paragraphs, 3);
}

#[test]
fn sentences() {
    let counts = count("One. Two! Three?", Algorithm::English, CjkMode::Office).unwrap();
    assert_eq!(counts.sentences, 3);
}

#[cfg(feature = "southeast-asian")]
#[test]
fn thai_uses_the_dictionary() {
    assert!(count("ภาษาไทย", Algorithm::Thai, CjkMode::Office).unwrap().words > 1);
}

#[cfg(not(feature = "southeast-asian"))]
#[test]
fn thai_without_backend_errors() {
    assert!(matches!(
        count("ภาษาไทย", Algorithm::Thai, CjkMode::Office),
        Err(Error::NoTokenizer(Algorithm::Thai))
    ));
}

#[cfg(all(feature = "japanese-icu", not(feature = "japanese-lindera")))]
#[test]
fn dictionary_mode_uses_icu_for_japanese() {
    assert_eq!(
        count("飲んだ", Algorithm::Japanese, CjkMode::Dictionary).unwrap().words,
        3
    );
}
