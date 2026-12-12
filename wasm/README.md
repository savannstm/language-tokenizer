# language-tokenizer-wasm

WASM bindings for [language-tokenizer](..).

## Installation

You can get pre-built WASM bindings through [Releases](https://github.com/savannstm/language-tokenizer/releases/latest).

To build it manually, you need [wasm-pack](https://github.com/wasm-bindgen/wasm-pack):

```bash
wasm-pack build --release --target web # output in pkg/
```

The package includes the full TypeScript reference in its `.d.ts` file.

## Usage

### Find a phrase and display the original text

In a browser, serve the web package over HTTP. Initialize it once before tokenizing.

```js
import init, {
  Algorithm,
  MatchMode,
  tokenize,
  findMatch,
} from "./wasm/pkg/language_tokenizer_wasm.js";

await init();
const words = (text) => tokenize(text, Algorithm.English, false);
const text = "The cats are sleeping";
const match = findMatch(
  words(text),
  words("cat"),
  Algorithm.English,
  MatchMode.exact(),
  false,
);
if (match) {
  // Prints "cats".
  // Offsets count Unicode code points. Array.from keeps surrogate pairs together.
  console.log(
    Array.from(text)
      .slice(match.offset, match.offset + match.len)
      .join(""),
  );
}
```

### Segment Japanese text with a local dictionary

The Node build initializes on import. For the Rust example’s Lindera backend, build with
`wasm-pack build wasm --target nodejs --out-dir pkg-node --locked --no-default-features --features japanese-lindera,lindera-bundle`.
Supply a ZIP of the compiled dictionary because WASM cannot open a filesystem directory directly.

```js
import { readFile } from "node:fs/promises";
import tokenizer from "./wasm/pkg-node/language_tokenizer_wasm.js";

const { Algorithm, setDictionaryBundle, tokenize } = tokenizer;
const bundle = await readFile("./ipadic-neologd.zip");
if (!setDictionaryBundle(Algorithm.Japanese, bundle)) {
  throw new Error("Could not configure the Japanese dictionary");
}
const tokens = tokenize("日本語の文章です", Algorithm.Japanese, false);
for (const token of tokens) console.log(token.text);
```

The default web package uses ICU for Japanese. See the [browser example](examples/index.html) for a complete page.

## License

Licensed under [WTFPL](https://www.wtfpl.net/).
