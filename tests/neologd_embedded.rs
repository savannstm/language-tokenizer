#![cfg(feature = "japanese-lindera-embed-ipadic-neologd")]

use language_tokenizer::{Algorithm, tokenize};

#[test]
fn neologd_is_default_and_segments_neologisms_and_base_forms() {
    // Plain IPADIC splits `東京スカイツリー` into `東京` + `スカイ` + `ツリー`; NEologd keeps it as one entry.
    let tokens = tokenize("東京スカイツリーで飲んだ", Algorithm::Japanese, false).unwrap();
    let actual: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();

    assert_eq!(
        actual,
        [("東京スカイツリー", 0, 8), ("で", 8, 1), ("飲む", 9, 2), ("だ", 11, 1)]
    );
}
