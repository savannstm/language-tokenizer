#![cfg(feature = "count")]

use language_tokenizer::{Algorithm, CjkMode, count};

#[path = "support/count_oracle.rs"]
mod count_oracle;

/// Cases where this crate differs from `LibreOffice` on purpose: it counts a Hangul word, not each syllable, a Thai word
/// from the dictionary, not each letter, and a half-width kana with its voicing mark as one.
const DIFFERENT: [&str; 4] = ["korean", "hangul-latin", "thai", "halfwidth-katakana"];

/// Compares `count` with the counts `LibreOffice` gave the same texts. `support/count_reference.json` is what
/// `libreoffice_counts.py` wrote for `support/count_corpus.json`. Lines are not blank in the corpus, as
/// `LibreOffice` counts empty paragraphs and this crate doesn't.
#[test]
fn matches_libreoffice() {
    let read = |json: &str| -> serde_json::Value { serde_json::from_str(json).unwrap() };
    let corpus = read(include_str!("support/count_corpus.json"));
    let reference = read(include_str!("support/count_reference.json"));

    let mut mismatches = Vec::new();
    for (case, expected) in corpus.as_array().unwrap().iter().zip(reference.as_array().unwrap()) {
        let name = case["name"].as_str().unwrap();
        assert_eq!(expected["name"], name);

        let algorithm = if name == "thai" {
            Algorithm::Thai
        } else {
            Algorithm::None
        };
        // Without a Thai segmenter the case has nothing to compare.
        let Ok(counts) = count(case["text"].as_str().unwrap(), algorithm, CjkMode::Office) else {
            assert_eq!(name, "thai");
            continue;
        };
        let actual = [counts.words, counts.chars, counts.paragraphs];
        let wanted = ["words", "chars", "paragraphs"].map(|key| expected[key].as_u64().unwrap() as usize);
        if (actual != wanted) != DIFFERENT.contains(&name) {
            mismatches.push(format!(
                "{name}: words/chars/paragraphs {actual:?}, LibreOffice {wanted:?}, expected equal: {}",
                !DIFFERENT.contains(&name)
            ));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn every_bmp_scalar_gives_consistent_counts() {
    // The rest of the planes only hold a few more kinds of character: emoji, ideographs and variation selectors.
    let astral = [
        '\u{1F600}',
        '\u{1F468}',
        '\u{1F3FB}',
        '\u{20000}',
        '\u{E0100}',
        '\u{E0001}',
    ];

    for c in (0..0x1_0000).filter_map(char::from_u32).chain(astral) {
        // A mark after a space and one before a letter, which segmenters glue to their neighbours.
        for input in [c.to_string(), format!("a {c}b"), format!("{c}\u{300}")] {
            for algorithm in [Algorithm::None, Algorithm::Japanese, Algorithm::Thai] {
                count_oracle::check_counts(&input, algorithm, CjkMode::Office);
                count_oracle::check_counts(&input, algorithm, CjkMode::Dictionary);
            }
        }
    }
}

#[test]
fn sentence_boundary_inside_a_grapheme_is_not_counted() {
    // UAX #29 breaks a sentence after `։`, but the Thai mark joins it into one grapheme, so the word has one sentence.
    let counts = count("a\u{589}\u{e33}b", Algorithm::None, CjkMode::Office).unwrap();
    assert_eq!((counts.chars, counts.sentences), (3, 1));
}
