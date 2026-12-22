# language-tokenizer

`language-tokenizer` is a convenience wrapper around various Unicode and Natural Language Processing libraries used for analyzing, segmenting and tokenizing text.

The main purpose of this library is to tokenize text and use it in matching.

Ports:

- [C API](capi/README.md) ([C17 example](capi/README.md#usage)).
- [WASM](wasm/README.md) ([browser and Node.js examples](wasm/README.md#usage)).
- [Python](python/README.md) ([Python 3.10 example](python/README.md#usage)).

## Installation

Requires Rust 1.89 or newer.

```sh
cargo add language-tokenizer --features snowball
```

### Features

No tokenizer is enabled by default.

| Feature | Gives you |
| --- | --- |
| `snowball` | All [Snowball](https://snowballstem.org/algorithms/) languages. Builds the C stemmers, so it needs a C compiler. |
| `system-snowball` | The same through an installed `libstemmer`. Excludes `snowball`. |
| `japanese-icu`, `chinese-icu` | Japanese and Chinese segmentation with ICU's built-in data. |
| `southeast-asian` | Burmese, Khmer, Lao and Thai segmentation with ICU. |
| `japanese-lindera`, `chinese-lindera`, `korean-lindera` | Japanese (IPADIC, `UniDic`), Chinese (CC-CEDICT) and Korean (ko-dic) segmentation with a Lindera dictionary. |
| `japanese-lindera-embed-ipadic`, `-ipadic-neologd`, `-unidic` | That Japanese dictionary inside the binary. |
| `chinese-lindera-embed`, `korean-lindera-embed` | CC-CEDICT or ko-dic inside the binary. |
| `lindera-bundle` | `set_dictionary_bundle`, which loads a zipped dictionary from memory. |
| `full` | `snowball`, the three `*-lindera` features and `southeast-asian`, with nothing embedded. |
| `count` | `count`: word, character, sentence and paragraph counts. |
| `serde` | Serialization for the public types. |

`lindera` and `icu` are the base features of those above and add no tokenizer alone.

## Usage

### Find a phrase and display the original text

Use the same algorithm for both inputs. With the `snowball` feature, English stemming lets a search for "cat" match "cats".

```rust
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
```

### Examples and tests

- [Examples guide](./examples/README.md)
- [Test guide](./tests/README.md)

### Tokenization

For processing Indo-European languages as well as Arabic, Indonesian etc., it uses custom normalization algorithm combined with battle-tested Snowball stemmer.

For processing CJK languages it uses `lindera` crate, which provides multiple dictionaries for Chinese, Japanese and Korean **or** ICU dictionary segmentation.

For processing Southeast Asian languages, it uses ICU dictionary segmentation.

Lindera-backed Japanese tokens are the dictionary base form (`飲んだ` becomes `飲む` and `だ`), so inflected words match; words the dictionary doesn't know stay as written. Chinese, Korean, Southeast Asian and ICU-backed Japanese text is only segmented, not stemmed, and ICU's segmentation of Chinese and Japanese is noticeably coarser or finer than a Lindera dictionary's in places.

Lindera's CJK dictionaries split at `.`, `,` and `'` (`3.14` becomes `3` and `14`, `don't` becomes `don` and `t`), while ICU keeps such words whole (and normalizes typographic apostrophes and dashes in tokens).

Every tokenizer drops standalone punctuation and spaces and normalizes Unicode, while token positions refer to the original text (Snowball and ICU retain word-internal `_`, and Japanese IPADIC retains `・` inside compound dictionary entries). Snowball and CJK text is normalized with NFKC before it is segmented (`ＡＢＣ` becomes `ABC`, `ｶﾞ` becomes `ガ`, `CO₂` becomes `co2` like `CO2`), Southeast Asian text with NFC, apart from full-width and half-width forms, which are folded too. Without `case_sensitive`, any embedded cased words in CJK and Southeast Asian text are lowercased (`ＡＢＣ` becomes `abc`).

Snowball tokenizers split elided words off the word they are attached to, each with its own position: French `l'homme` and `jusqu'à`, Italian `dell'arte` and `mezz'ora`, Catalan `d'aigua`, Portuguese `d'água`, Yiddish `כ'האָב`. The elided part is stemmed like any word, so `quest'anno` matches `questo anno`. Italian `E'` reads as `È`, and Catalan `l•l` as `l·l`. A dotted capital `İ` lowercases to a plain `i` in every language, so `İstanbul` matches `Istanbul`.

### Counting

`count` reports the words, characters (with and without spaces), sentences and paragraphs of the original text, without stemming. Characters are Unicode grapheme clusters, line breaks are not characters, and a word with an apostrophe (`l'homme`, `don't`) is one word.

With `CjkMode::Office` (the default) words are counted as in Word and `LibreOffice`: text is split at spaces, line breaks and en and em dashes, so `e-mail`, `U.S.A.`, `555-1234`, `https://example.com` and a lone `&` are one word each, and every Han character, kana and CJK punctuation mark is a word of its own. Hangul is split at spaces, where `LibreOffice` counts each syllable. Thai, Lao, Khmer and Burmese (`southeast-asian`) use ICU dictionary segmentation, where `LibreOffice` counts each letter. With `CjkMode::Dictionary`, Chinese, Japanese and Korean use the Lindera or ICU segmentation described above, which also splits `don't` in Lindera. The counts of `tests/support/count_corpus.json` match `LibreOffice` apart from these cases (see [Test guide](./tests/README.md)).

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
- **Lindera `UniDic`** splits Latin words and numbers that it doesn't list into single characters (`Rust` becomes `R`, `u`, `s` and `t`, `3.14` becomes `3`, `1` and `4`), so prefer IPADIC or ICU for text with many of them.
- **Lindera CC-CEDICT** doesn't fold simplified and traditional characters (`天安门` and `天安門` differ), and misreads some ambiguous runs (`研究生命起源` becomes `研究生`, `命`, `起源`).
- **Lindera ko-dic** tokens are surface forms, not lemmas: `갔다` (`갔`, `다`), `갑니다` and `가다` (`가`, `다`) don't match each other.
- **Counting** doesn't match `LibreOffice` on three kinds of text: Hangul (a word per space, not per syllable), Thai, Lao, Khmer and Burmese (dictionary words with `southeast-asian`, a letter each in `LibreOffice`, and one word per space without it) and half-width kana with a voicing mark (`ｶﾞ`, one word). Chinese and Japanese words are single characters in `CjkMode::Office`, not dictionary words, and Lindera splits `don't` in `CjkMode::Dictionary`. Characters without spaces and sentences are not compared, since `LibreOffice` doesn't report them, and a sentence is an UAX #29 sentence that starts a grapheme, so `Dr. Smith` may be two. Empty paragraphs are not counted, but `LibreOffice` counts them.
- **UAX #29** word segmentation splits hyphenated words (`e-mail` becomes `e` and `mail`) and keeps dotted abbreviations whole (`U.S.A.` and `USA` differ).

### Dictionaries

ICU needs no dictionary. A Lindera backend returns `Error::NoDictionary` unless it has one, from the first of these:

- `set_dictionary_path`, a compiled dictionary directory, or `set_dictionary_bundle`, a zipped one (`lindera-bundle`).
- A `*-lindera-embed*` feature. With several Japanese ones, `set_japanese_embedded_dictionary` picks.

Configure it before the first `tokenize` call for that language: a loaded dictionary is shared across threads and stays. A language with both `*-lindera` and `*-icu` enabled uses Lindera. Korean has no ICU backend. `ipadic-neologd` adds well over a gigabyte to the binary and is slow to compile, so prefer a runtime path, `ipadic` or ICU unless you need its slang coverage.

### System Snowball

`system-snowball` links `libstemmer` through `pkg-config` or the standard library paths. `SNOWBALL_LIB_DIR` adds a search path and `SNOWBALL_STATIC=1` prefers static linking. An algorithm the linked library lacks, such as `Lovins`, returns `Error::NoTokenizer`.

## Support

[Me](https://github.com/savannstm), the maintainer of this project, is a poor college student from Eastern Europe.

If you could, please consider supporting us through:

- [Boosty](https://boosty.to/mcdeimos) (has lower fees)
- [Ko-fi](https://ko-fi.com/savannstm)

Even if you don't, we will still continue working on the project anyways.

## License

Licensed under [WTFPL](https://www.wtfpl.net/).
