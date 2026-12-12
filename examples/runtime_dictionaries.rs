//! Runtime and embedded Lindera dictionary configuration example.
//!
//! Run with embedded dictionaries:
//! `cargo run --example runtime_dictionaries --features "japanese-lindera-embed-ipadic,chinese-lindera-embed,korean-lindera-embed"`
//!
//! Or point at on-disk Lindera dictionary directories via `LT_JP_DICT` / `LT_ZH_DICT` / `LT_KO_DICT`:
//! `LT_JP_DICT=/path/to/ipadic cargo run --example runtime_dictionaries --features "japanese-lindera,chinese-lindera,korean-lindera"`

#[cfg(any(
    feature = "japanese-lindera",
    feature = "chinese-lindera",
    feature = "korean-lindera"
))]
use std::path::PathBuf;

#[cfg(any(
    feature = "japanese-lindera",
    feature = "chinese-lindera",
    feature = "korean-lindera"
))]
use language_tokenizer::{Algorithm, set_dictionary_path, tokenize};
#[cfg(feature = "japanese-lindera")]
use language_tokenizer::{JapaneseDictionaryKind, set_japanese_embedded_dictionary};

#[allow(
    clippy::unnecessary_wraps,
    reason = "The example keeps one result signature across optional dictionary features."
)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "japanese-lindera")]
    {
        if let Some(dir) = std::env::var_os("LT_JP_DICT") {
            let applied = set_dictionary_path(Algorithm::Japanese, Some(PathBuf::from(dir)));
            println!("Applied custom Japanese dictionary path: {applied}");
        } else {
            let kind = match std::env::var("LT_JP_EMBED").as_deref() {
                Ok("neologd") => JapaneseDictionaryKind::IpadicNeologd,
                Ok("unidic") => JapaneseDictionaryKind::Unidic,
                _ => JapaneseDictionaryKind::Ipadic,
            };
            let applied = set_japanese_embedded_dictionary(kind);
            println!("Selected embedded Japanese dictionary {kind:?}: {applied}");
        }

        match tokenize("東京都に住んでいます。", Algorithm::Japanese, false) {
            Ok(tokens) => println!("Japanese tokens: {tokens:?}"),
            Err(err) => println!("Japanese failed: {err}"),
        }
    }

    #[cfg(feature = "chinese-lindera")]
    {
        if let Some(dir) = std::env::var_os("LT_ZH_DICT") {
            let applied = set_dictionary_path(Algorithm::Chinese, Some(PathBuf::from(dir)));
            println!("Applied custom Chinese dictionary path: {applied}");
        }
        match tokenize("我在北京学习中文。", Algorithm::Chinese, false) {
            Ok(tokens) => println!("Chinese tokens: {tokens:?}"),
            Err(err) => println!("Chinese failed: {err}"),
        }
    }

    #[cfg(feature = "korean-lindera")]
    {
        if let Some(dir) = std::env::var_os("LT_KO_DICT") {
            let applied = set_dictionary_path(Algorithm::Korean, Some(PathBuf::from(dir)));
            println!("Applied custom Korean dictionary path: {applied}");
        }
        match tokenize("서울역에서 기차를 탔습니다.", Algorithm::Korean, false) {
            Ok(tokens) => println!("Korean tokens: {tokens:?}"),
            Err(err) => println!("Korean failed: {err}"),
        }
    }

    #[cfg(not(any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    )))]
    {
        println!(
            "Enable at least one `*-lindera` feature (for example `japanese-lindera-embed-ipadic`) to run this \
             example."
        );
    }

    Ok(())
}
