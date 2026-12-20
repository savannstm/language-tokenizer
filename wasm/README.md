# language-tokenizer-wasm

WebAssembly bindings for [`language-tokenizer`](..).

## Installation

For browsers, extract `language-tokenizer-web-wasm32-unknown-unknown.tar.gz` from [Releases](https://github.com/savannstm/language-tokenizer/releases/latest) into `wasm/pkg/`. To build either target from the repository root, use [wasm-pack](https://github.com/wasm-bindgen/wasm-pack).

```sh
wasm-pack build wasm --release --target web
wasm-pack build wasm --release --target nodejs --out-dir pkg-node
```

Serve the web build over HTTP and await its default initializer once before calling the API. The Node.js build initializes on import.

The default Japanese backend is ICU. To use Lindera, enable `japanese-lindera,lindera-bundle` and supply a compiled dictionary ZIP before tokenizing Japanese for the first time.

```sh
wasm-pack build wasm --release --target web -- --features japanese-lindera,lindera-bundle
```

## Usage

- [Browser](examples/index.html) - Tokenize text and inspect the matches. Run `python -m http.server --bind 127.0.0.1 --directory wasm` and open [the example](http://127.0.0.1:8000/examples/).
- [Node.js](examples/basic.mjs) - Find stemmed matches and segment Japanese and Thai. Run `node wasm/examples/basic.mjs`.

See the [examples](examples/README.md) and [tests](tests/README.md) for commands and required inputs.

### Find matches in the original text

`tokenize` returns tokens for `findMatch` and `findAllMatches`. Match offsets count Unicode code points. Slice `Array.from(text)` to recover the original span. To search one text for many needles, wrap its tokens in `new Haystack(tokens)` and call its `findMatch` and `findAllMatches`, which skip copying the tokens on every call. Missing dictionaries and invalid thresholds throw errors.

Use the same algorithm for the query and the text. See [finding every match](examples/basic.mjs).

### Count words and characters

`count(text, algorithm, cjkMode)` returns `{ words, chars, charsNoSpaces, sentences, paragraphs }`. `CjkMode.Office` counts each Han character and kana as a word, `CjkMode.Dictionary` uses the backend of the algorithm.

### Configure dictionaries

Pass ZIP bytes to `setDictionaryBundle` or select an embedded Japanese dictionary with `setJapaneseEmbeddedDictionary`. Configure each language before its first use. See [runtime dictionaries](examples/runtime_dictionaries.mjs).

The API is documented on its declarations in the generated `language_tokenizer_wasm.d.ts`.

## License

Licensed under [WTFPL](https://www.wtfpl.net/).
