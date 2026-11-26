// Needs another embedded dictionary compiled: without one, the fallback also fails and a no-op setter passes.
#![cfg(all(
    feature = "japanese-lindera",
    not(feature = "japanese-lindera-embed-unidic"),
    any(
        feature = "japanese-lindera-embed-ipadic",
        feature = "japanese-lindera-embed-ipadic-neologd"
    ),
))]

use language_tokenizer::{Algorithm, Error, JapaneseDictionaryKind, set_japanese_embedded_dictionary, tokenize};

// The embedded dictionary kind is process-global, so this binary holds the only test that sets it.
#[test]
fn unidic_selection_without_unidic_feature_is_no_dictionary() {
    set_japanese_embedded_dictionary(JapaneseDictionaryKind::Unidic);

    assert!(matches!(
        tokenize("日本語", Algorithm::Japanese, false),
        Err(Error::NoDictionary(Algorithm::Japanese, _))
    ));
}
