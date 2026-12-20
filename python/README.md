# language-tokenizer

Python bindings for [`language-tokenizer`](..), imported as `language_tokenizer`.

## Installation

Download the wheel for your platform (`language_tokenizer-<version>-cp310-abi3-<platform>.whl`) from [Releases](https://github.com/savannstm/language-tokenizer/releases/latest) and run `python -m pip install <wheel>`. Wheels support GIL-enabled CPython 3.10+ on x86-64 Windows and x86-64 Linux with glibc 2.28+ or musl 1.2+.

To install from source, you need maturin 1.16+. The Python profiles enable panic unwinding.

```sh
maturin develop -m python/Cargo.toml --profile python-dev
python -m unittest discover -s python/tests
```

The wheels use Lindera for Japanese, Chinese and Korean. Configure a compiled dictionary directory or ZIP for each language before its first use. This setting applies to the entire process.

## Usage

[`basic.py`](examples/basic.py) - Find stemmed matches and segment Japanese and Thai.

From the repository root, run `python python/examples/basic.py`.

See the [examples](examples/README.md) and [tests](tests/README.md) for commands and required inputs.

### Find matches in the original text

`tokenize` returns tokens for `find_match` and `find_all_matches`. A first match is a span or `None`. Recover the original text with `text[hit.offset:hit.offset + hit.len]`. To search one text for many needles, pass `Haystack(tokens)` instead of the token list, which skips copying the tokens on every call. Catch `TokenizerError` for unavailable algorithms or dictionaries.

Use the same algorithm for the query and the text. See [finding every match](examples/basic.py).

### Count words and characters

`count(text, algorithm, cjk_mode=CjkMode.OFFICE)` returns `Counts(words, chars, chars_no_spaces, sentences, paragraphs)`. `CjkMode.OFFICE` counts each Han character and kana as a word, `CjkMode.DICTIONARY` uses the backend of the algorithm.

### Configure dictionaries

Use `set_dictionary_path` for a compiled directory, `set_dictionary_bundle` for ZIP bytes or `set_japanese_embedded_dictionary` for embedded Japanese data. Configure each language before its first use. See [runtime dictionaries](examples/runtime_dictionaries.py).

The API is documented on its declarations in [`__init__.pyi`](bindings/language_tokenizer/__init__.pyi).

## License

Licensed under [WTFPL](https://www.wtfpl.net/).
