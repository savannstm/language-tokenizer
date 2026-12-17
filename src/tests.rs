use super::snowball::{MAX_STEMMED_BYTES, NAMES};
use super::{Algorithm, normalize_punctuation, tokenize};

#[test]
fn typographic_punctuation_maps_to_ascii() {
    // Dashes U+2010..U+2015 -> `-`, single quotes U+2018..U+201B / U+05F3 -> `'`, double quotes U+201C..U+201F -> `"`.
    let cases = [
        ('\u{2010}'..='\u{2015}', '-'),
        ('\u{2018}'..='\u{201B}', '\''),
        ('\u{05F3}'..='\u{05F3}', '\''),
        ('\u{201C}'..='\u{201F}', '"'),
    ];

    for (range, ascii) in cases {
        for c in range {
            assert_eq!(normalize_punctuation(c), ascii, "U+{:04X}", c as u32);
        }
    }
}

#[test]
fn overlong_words_are_not_stemmed() {
    let word = "a".repeat(MAX_STEMMED_BYTES + 1) + "ing";

    let texts: Vec<String> = tokenize(&word, Algorithm::English, false)
        .unwrap()
        .into_iter()
        .map(|token| token.text)
        .collect();
    assert_eq!(texts, [word]);
}

#[test]
fn snowball_names_follow_the_algorithm_order() {
    for (index, name) in NAMES.iter().enumerate() {
        let algorithm = Algorithm::try_from(index as i8).unwrap();
        assert!(algorithm.is_snowball());
        assert_eq!(name.replace('_', ""), algorithm.name().to_ascii_lowercase());
    }
    assert!(!Algorithm::try_from(NAMES.len() as i8).unwrap().is_snowball());
}
