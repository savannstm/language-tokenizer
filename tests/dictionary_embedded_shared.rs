#![cfg(feature = "japanese-lindera-embed-ipadic")]

use language_tokenizer::{
    Algorithm, JapaneseDictionaryKind, set_dictionary_path, set_japanese_embedded_dictionary, tokenize,
};
use std::{path::PathBuf, thread};

#[test]
fn settings_are_refused_once_the_shared_tokenizer_is_built() {
    assert!(set_japanese_embedded_dictionary(JapaneseDictionaryKind::Ipadic));
    let tokens = tokenize("日本語 です", Algorithm::Japanese, false).unwrap();

    assert!(!set_dictionary_path(
        Algorithm::Japanese,
        Some(PathBuf::from("/nonexistent"))
    ));
    assert!(!set_japanese_embedded_dictionary(JapaneseDictionaryKind::Ipadic));

    for token in &tokens {
        let original: String = "日本語 です"
            .chars()
            .skip(token.start as usize)
            .take(token.len as usize)
            .collect();
        assert_eq!(token.text, original);
    }

    thread::scope(|scope| {
        scope.spawn(|| assert_eq!(tokenize("日本語 です", Algorithm::Japanese, false).unwrap(), tokens));
    });
}
