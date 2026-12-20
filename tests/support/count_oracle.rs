//! Checks on counts that hold for any input, shared by `tests/count.rs` and the AFL harness in
//! `fuzz/fuzz_targets/count.rs`.

use language_tokenizer::{Algorithm, CjkMode, count};

/// Panics unless `count` of `text` is plausible: no more spaceless characters than characters, no more words or
/// sentences than characters, and, with the dictionary segmenters aside, each count of two copies of `text` is
/// twice the count of one.
pub fn check_counts(text: &str, algorithm: Algorithm, mode: CjkMode) {
    // No backend or dictionary for this algorithm.
    let Ok(counts) = count(text, algorithm, mode) else {
        return;
    };

    assert!(counts.chars_no_spaces <= counts.chars, "{counts:?} for {text:?}");
    assert!(counts.sentences <= counts.chars, "{counts:?} for {text:?}");
    assert!(counts.paragraphs <= counts.chars, "{counts:?} for {text:?}");

    // The segmenters decide where a word ends, so only the space-separated count is simple.
    if algorithm.is_southeast_asian() || (mode == CjkMode::Dictionary && algorithm.is_cjk()) {
        return;
    }
    assert!(counts.words <= counts.chars, "{counts:?} for {text:?}");

    // A line break separates words, graphemes, and paragraphs, so the halves do not affect each other.
    let doubled = count(&format!("{text}\n{text}"), algorithm, mode).unwrap();
    assert_eq!(doubled.words, counts.words * 2, "{text:?}");
    assert_eq!(doubled.chars, counts.chars * 2, "{text:?}");
    assert_eq!(doubled.chars_no_spaces, counts.chars_no_spaces * 2, "{text:?}");
    assert_eq!(doubled.paragraphs, counts.paragraphs * 2, "{text:?}");
}
