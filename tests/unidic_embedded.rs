#![cfg(feature = "japanese-lindera-embed-unidic")]

use language_tokenizer::{Algorithm, JapaneseDictionaryKind, set_japanese_embedded_dictionary, tokenize};

#[test]
fn unidic_uses_orthographic_base_form() {
    assert!(set_japanese_embedded_dictionary(JapaneseDictionaryKind::Unidic));

    let tokens = tokenize("飲んだ。コーヒーを飲む。㍿東京", Algorithm::Japanese, false).unwrap();
    let actual: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();

    assert_eq!(
        actual,
        [
            ("飲む", 0, 2),
            ("だ", 2, 1),
            ("コーヒー", 4, 4),
            ("を", 8, 1),
            ("飲む", 9, 2),
            ("株式", 12, 1),
            ("会社", 12, 1),
            ("東京", 13, 2),
        ]
    );
}
