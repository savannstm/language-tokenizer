# language-tokenizer-capi

C bindings for [`language-tokenizer`](..).

## Installation

Download the archive for your platform (`language-tokenizer-std-<target>.tar.gz`) from [Releases](https://github.com/savannstm/language-tokenizer/releases/latest), or install from the repository root with [cargo-c](https://github.com/lu-zero/cargo-c).

```sh
cargo cinstall --release -p language-tokenizer-capi --prefix=/usr/local
```

For builds that load Lindera dictionaries at runtime, configure the dictionary path before tokenizing that language for the first time. Enable those builds with `japanese-lindera`, `chinese-lindera` or `korean-lindera`, plus `lindera-bundle` to load ZIP dictionaries.

```sh
cargo cinstall --release -p language-tokenizer-capi --features japanese-lindera,lindera-bundle --prefix=/usr/local
```

## Usage

[`basic.c`](examples/basic.c) - Find stemmed matches and segment Japanese and Thai with the default build.

From `capi/` with the installed library on the search path, compile and run the C17 application.

```sh
cc -std=c17 examples/basic.c $(pkg-config --cflags --libs language_tokenizer) -o basic
./basic
```

See the [examples](examples/README.md) and [tests](tests/README.md) for commands and required inputs.

### Find matches in the original text

`lt_tokenize` writes a token list through its output pointer. Pass the data and lengths of two lists to `lt_find_match`. On failure, read `lt_last_error_code()` and `lt_last_error_message()` before the next call.

Read all hits from `lt_find_all_matches` with `lt_matches_data` and `lt_matches_len`. Offsets count Unicode code points. See [finding every match](examples/basic.c). To search one text for many needles, pass its `LtTokenList` to `lt_find_match_in` or `lt_find_all_matches_in`, which skip copying the haystack on every call.

### Count words and characters

`lt_count` writes an `LtCounts` with the words, characters, sentences and paragraphs of a text. `LT_CJK_MODE_OFFICE` counts each Han character and kana as a word, `LT_CJK_MODE_DICTIONARY` uses the backend of the algorithm. It fails with `LT_ERROR_CODE_NO_TOKENIZER` in a build without the `count` feature.

### Configure dictionaries

Use `lt_set_dictionary_path` for a compiled directory or `lt_set_japanese_embedded_dictionary` for a bundled Japanese dictionary. Configure each language before its first use. See [runtime dictionaries](examples/runtime_dictionaries.c).

The API is documented on its declarations in the `language_tokenizer/language_tokenizer.h` header.

## License

Licensed under [WTFPL](https://www.wtfpl.net/).
