# language-tokenizer

`language-tokenizer` is a convenience wrapper around various Unicode and Natural Language Processing libraries used for analyzing, segmenting and tokenizing text.

The main purpose of this library is to tokenize text and use it in matching.

Ports:

- [C API](capi/README.md) - C bindings.
- [WASM](wasm/README.md) - WebAssembly bindings.
- [Python](python/README.md) - Python bindings.

## Installation

```sh
cargo add language-tokenizer --features snowball
```

## Usage

### Find a phrase and display the original text

Use the same algorithm for both inputs. With the `snowball` feature, English stemming lets a search for “cat” match “cats”.

```rust
# #[cfg(feature = "snowball")]
# {
use language_tokenizer::{Algorithm, MatchMode, MatchResult, find_match, tokenize};

let text = "The cats are sleeping";
let tokens = tokenize(text, Algorithm::English, false).unwrap();
let query = tokenize("cat", Algorithm::English, false).unwrap();

if let Some(MatchResult::Exact { offset, len }) =
    find_match(&tokens, &query, Algorithm::English, MatchMode::Exact, false)
{
    // Offsets count Unicode characters in the input, even when the stem is shorter.
    let hit: String = text.chars().skip(offset as usize).take(len as usize).collect();
    assert_eq!(hit, "cats");
} else {
    panic!("expected a match");
}
# }
```

### Segment Japanese text with a local dictionary

Enable `japanese-lindera` and configure a compiled dictionary before the first call for that language.

```rust,no_run
# #[cfg(feature = "japanese-lindera")]
# {
use language_tokenizer::{set_dictionary_path, tokenize, Algorithm};
use std::path::PathBuf;

set_dictionary_path(Algorithm::Japanese, Some(PathBuf::from("/path/to/ipadic-neologd")));

let tokens = tokenize("日本語の文章です", Algorithm::Japanese, false).unwrap();
for token in tokens { println!("{}", token.text); }
# }
```

A dictionary is shared across threads once loaded. Without a path, bundle or embedded dictionary, the Lindera backend returns `Error::NoDictionary`.
For a ZIP archive, enable `lindera-bundle` and pass its bytes to `set_dictionary_bundle`.

For other operations, see the [Rust API reference](https://docs.rs/language-tokenizer/).

## Tokenization

For processing Indo-European languages as well as Arabic, Indonesian etc., it uses custom normalization algorithm combined with battle-tested Snowball stemmer.

For processing CJK languages it uses `lindera` crate, which provides multiple dictionaries for Chinese, Japanese and Korean **or** ICU dictionary segmentation.

For processing Southeast Asian languages, it uses ICU dictionary segmentation.

Lindera-backed Japanese tokens are the dictionary base form (`飲んだ` becomes `飲む` and `だ`), so inflected words match; words the dictionary doesn't know stay as written. Chinese, Korean, Southeast Asian and ICU-backed Japanese text is only segmented, not stemmed, and ICU's segmentation of Chinese and Japanese is noticeably coarser or finer than a Lindera dictionary's in places.

Lindera's CJK dictionaries split at `.`, `,` and `'` (`3.14` becomes `3` and `14`, `don't` becomes `don` and `t`), while ICU keeps such words whole (and normalizes typographic apostrophes and dashes in tokens).

Every tokenizer drops standalone punctuation and spaces and normalizes Unicode, while token positions refer to the original text (Snowball and ICU retain word-internal `_`, and Japanese IPADIC retains `・` inside compound dictionary entries). Snowball and CJK text is normalized with NFKC before it is segmented (`ＡＢＣ` becomes `ABC`, `ｶﾞ` becomes `ガ`, `CO₂` becomes `co2` like `CO2`), Southeast Asian text with NFC, apart from full-width and half-width forms, which are folded too. Without `case_sensitive`, any embedded cased words in CJK and Southeast Asian text are lowercased (`ＡＢＣ` becomes `abc`).

Snowball tokenizers split elided words off the word they are attached to, each with its own position: French `l'homme` and `jusqu'à`, Italian `dell'arte` and `mezz'ora`, Catalan `d'aigua`, Portuguese `d'água`, Yiddish `כ'האָב`. The elided part is stemmed like any word, so `quest'anno` matches `questo anno`. Italian `E'` reads as `È`, and Catalan `l•l` as `l·l`. A dotted capital `İ` lowercases to a plain `i` in every language, so `İstanbul` matches `Istanbul`.

### Known limitations

These come from the upstream stemmers, dictionaries and segmenters, not from this crate's normalization:

- **Snowball German** reads every `ae`, `oe` and `ue` as an umlaut: `Poet` stems like `Pot`, `Michael` to `michal`, `Duett` to `dutt`, `aktuell` to `aktull`.
- **Snowball Arabic** strips `ال` and `بال` but not `وال`: `والكتاب` stays whole while `بالكتاب` becomes `كتاب`.
- **Snowball Hindi** keeps the nukta: `क़िताब` and `किताब` differ.
- **Snowball Dutch** keeps accents of emphasis: `vóór` and `voor`, `één` and `een` differ.
- **Snowball Turkish** stems proper nouns like other words: `Iğdır` becomes `ık`.
- **ICU Japanese** splits inflected words into single characters (`飲んだ` becomes `飲`, `ん`, `だ`), so prefer Lindera for Japanese.
- **ICU Southeast Asian** dictionaries keep some compounds whole: Lao `ສະບາຍດີ` and `ຂອບໃຈ`, Thai `เชียงใหม่` and Burmese `မြန်မာဘာသာ` are one token each, while Thai `เรียนรู้` is two. Burmese text in the legacy Zawgyi encoding isn't recognized.
- **Lindera IPADIC** splits some loanwords (`スマートフォン` becomes `スマート` and `フォン`).
- **Lindera CC-CEDICT** doesn't fold simplified and traditional characters (`天安门` and `天安門` differ), and misreads some ambiguous runs (`研究生命起源` becomes `研究生`, `命`, `起源`).
- **Lindera ko-dic** tokens are surface forms, not lemmas: `갔다` (`갔`, `다`), `갑니다` and `가다` (`가`, `다`) don't match each other.
- **UAX #29** word segmentation splits hyphenated words (`e-mail` becomes `e` and `mail`) and keeps dotted abbreviations whole (`U.S.A.` and `USA` differ).

## Features

No tokenizer is available by default, you should opt-in everything manually with features.

- `snowball` - Enables tokenization for [all languages supported by Snowball](https://snowballstem.org/algorithms/), compiling the upstream Snowball C stemmers from source at build time (requires a C compiler).
- `system-snowball` - Links an existing system/user-built `libstemmer` (`-lstemmer`) via `pkg-config` or standard library paths instead of compiling Snowball from source. Mutually exclusive with `snowball` (`compile_error!`). Optional environment overrides: `SNOWBALL_LIB_DIR` (explicit native search path) and `SNOWBALL_STATIC=1` (prefer static linking). Algorithms omitted from the linked `libstemmer` (such as `Lovins` in standard distributions, or newer Snowball algorithms in older packages) return `Error::NoTokenizer(algorithm)`.

- `japanese-lindera` - Enables Lindera-backed Japanese tokenization, loaded from a path set via `set_dictionary_path` (see above).
- `chinese-lindera` - Enables Lindera-backed Chinese tokenization (`cc-cedict` dictionary format), loaded from a path.
- `korean-lindera` - Enables Lindera-backed Korean tokenization (`ko-dic` dictionary format), loaded from a path.

- `japanese-icu` - Enables tokenization for Japanese using ICU's built-in segmentation data. No dictionary needed. If `japanese-lindera` is also enabled, it takes precedence.
- `chinese-icu` - Enables tokenization for Chinese using ICU's built-in segmentation data. No dictionary needed. If `chinese-lindera` is also enabled, it takes precedence. Korean has no ICU equivalent - `korean-lindera` is the only option.

- `japanese-lindera-embed-ipadic` / `japanese-lindera-embed-ipadic-neologd` / `japanese-lindera-embed-unidic` - Additive on top of `japanese-lindera`: bundles the named dictionary into the binary as a compile-time fallback for when no path is set at runtime. Any combination may be enabled at once - `set_japanese_embedded_dictionary` picks which one is used at runtime (see above). **`ipadic-neologd` alone adds well over a gigabyte to the binary and is slow to compile - reach for a runtime path, `ipadic`, or ICU instead unless you specifically need its slang/neologism coverage.**
- `chinese-lindera-embed` - Additive on top of `chinese-lindera`: bundles `cc-cedict`.
- `korean-lindera-embed` - Additive on top of `korean-lindera`: bundles `ko-dic`.

- `lindera` / `icu` - Base features, enabled by the ones above. On their own they add no tokenizer.
- `lindera-bundle` - Disabled by default (`zip` dependency). Adds `set_dictionary_bundle` (`lt_set_dictionary_bundle` in C API, `setDictionaryBundle` in WASM) to load a pre-built Lindera `.zip` dictionary archive from memory.

- `southeast-asian` - Enables tokenization for Southeast Asian languages, such as Burmese, Khmer, Lao, and Thai using ICU dictionaries.

- `full` - Shorthand for `snowball`, `japanese-lindera`, `chinese-lindera`, `korean-lindera`, `southeast-asian` - the smallest-binary CJK setup (path-loaded, nothing embedded). Add the `*-embed-*` features separately if you want a bundled fallback dictionary.

- `serde` - Some serialization/deserialization for types.

## Support

[Me](https://github.com/savannstm), the maintainer of this project, is a poor college student from Eastern Europe.

If you could, please consider supporting us through:

- [Boosty](https://boosty.to/mcdeimos) (has lower fees)
- [Ko-fi](https://ko-fi.com/savannstm)

Even if you don't, we will still continue working on the project anyways.

## License

Licensed under [WTFPL](https://www.wtfpl.net/).
