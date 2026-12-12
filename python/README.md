# Python bindings

## Installation

Install the appropriate `.whl` from the project's GitHub releases with `python -m pip install /path/to/downloaded.whl`. Standard CPython 3.10+ on Windows x86-64 and glibc Linux x86-64 (glibc 2.17+) is supported. Alpine/musl and free-threaded interpreters require separate builds and are not release targets.

See the [Python signatures](bindings/language_tokenizer/__init__.pyi) for the full interface.

## Usage

These examples follow the [Rust walkthroughs](https://docs.rs/language-tokenizer/latest/language_tokenizer/#usage).

### Find a phrase and display the original text

```python
from language_tokenizer import Algorithm, MatchMode, tokenize, find_match

haystack = tokenize("The cats are sleeping", Algorithm.ENGLISH, False)
needle = tokenize("cat", Algorithm.ENGLISH, False)
# Search the normalized tokens. The result still indexes the original text.
match = find_match(haystack, needle, Algorithm.ENGLISH, MatchMode.exact(), False)
assert match is not None
assert match.kind == "exact"
print("The cats are sleeping"[match.offset:match.offset + match.len])  # cats
```

### Segment Japanese text with a local dictionary

Published wheels include bundled Snowball, Southeast Asian ICU and Japanese/Chinese/Korean Lindera backends. They embed no Lindera dictionaries. Supply compatible prebuilt Lindera dictionary directories or ZIP archives, such as those from [Lindera releases](https://github.com/lindera/lindera/releases). Raw source lexicons are not compiled dictionaries. Dictionary versions and formats must match the Lindera version used by the base crate.

```python
from pathlib import Path
from language_tokenizer import Algorithm, set_dictionary_path, tokenize

set_dictionary_path(Algorithm.JAPANESE, Path("/path/to/ipadic-neologd"))
tokens = tokenize("日本語の文章です", Algorithm.JAPANESE, False)
print([token.text for token in tokens])
```

Configuration is process-global and the last source wins until the first successful tokenization for that language. Setters return `False` after initialization or for languages without a matching compiled backend. Failed path loads can be corrected. ZIP errors raise `NoDictionaryError`; there is a 2 GiB unpacked-size limit. Successful ZIP configuration validates and retains a dictionary in memory. Configure before starting concurrent tokenization; no reset or per-instance settings are available.

Lindera takes compile-time precedence over ICU for the same language. Published wheels therefore require runtime dictionaries for all three CJK languages, with no ICU fallback. Embedded Japanese selection is exposed but cannot supply dictionaries absent from a wheel.

Offsets and lengths count Unicode code points in the original input, so they work with Python slices; normalized/stemmed token text may have a different length. The base crate uses 32-bit offsets; inputs beyond that range are outside its supported offset representation. Python lone surrogates cannot be represented in Rust UTF-8 strings and raise `UnicodeEncodeError`.

## Build and test

Install Rust 1.89 or newer, a C compiler and Python 3.10+. From the repository root:

```sh
python -m pip install 'maturin>=1.16,<2'
maturin build --manifest-path python/Cargo.toml --profile python-dist --locked --out target/python-dist
python -m pip install target/python-dist/*.whl
python -m unittest discover -s python/tests -v
python python/examples/basic.py
```

Use the platform's wheel path or glob expansion when installing on Windows. On Windows, apply your build environment setup before invoking native tools.

Cargo backend features mirror the base crate, including all embedded dictionaries and `system-snowball`; use `--no-default-features --features ...` with Maturin for a custom build. Bundled and system Snowball are mutually exclusive. For smaller ICU-based CJK builds, enable `snowball,japanese-icu,chinese-icu,southeast-asian`; Korean requires Lindera. Runtime setters remain available and return `False` when the required backend is absent. Embedded features change distribution size and may introduce dictionary-specific license obligations.

Rust Serde traits and C-string representations are not duplicated: use enum integers/names and ordinary Python fields (or `dataclasses.asdict`) to serialize values.

Set `LT_JAPANESE_DICT_DIR`, `LT_CHINESE_DICT_DIR` and `LT_KOREAN_DICT_DIR` to run successful path/ZIP integration tests. Each successful-load case runs in a separate process. CI supplies these fixtures and tests release wheels on CPython 3.10 through 3.15 on both platforms.

## License

Licensed under [WTFPL](https://www.wtfpl.net/).
