// Needs another embedded dictionary compiled: without one, the fallback also fails and a no-op setter passes.
#![cfg(all(
    feature = "japanese-lindera",
    not(feature = "japanese-lindera-embed-ipadic-neologd"),
    any(feature = "japanese-lindera-embed-ipadic", feature = "japanese-lindera-embed-unidic"),
))]

use language_tokenizer::{Algorithm, Error, JapaneseDictionaryKind, set_japanese_embedded_dictionary, tokenize};

// The embedded dictionary kind is process-global, so this binary holds the only test that sets it.
#[test]
fn neologd_selection_without_neologd_feature_is_no_dictionary() {
    set_japanese_embedded_dictionary(JapaneseDictionaryKind::IpadicNeologd);

    assert!(matches!(
        tokenize("日本語", Algorithm::Japanese, false),
        Err(Error::NoDictionary(Algorithm::Japanese, _))
    ));
}
