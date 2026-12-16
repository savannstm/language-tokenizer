# WebAssembly examples

Run from the repository root. Build the Node.js package before running a `.mjs` example.

```sh
wasm-pack build wasm --release --target nodejs --out-dir pkg-node
```

## [`basic.mjs`](basic.mjs)

Stems English text, finds the first and every match of a query, matches across capitalisation, then segments Japanese and Thai.

```sh
node wasm/examples/basic.mjs
```

## [`runtime_dictionaries.mjs`](runtime_dictionaries.mjs)

Loads Lindera dictionary ZIPs at run time. Build the package with the dictionary features first. The arguments are the Japanese, Chinese and Korean archives, all optional.

```sh
wasm-pack build wasm --release --target nodejs --out-dir pkg-node -- --features japanese-lindera,chinese-lindera,korean-lindera,lindera-bundle
node wasm/examples/runtime_dictionaries.mjs ipadic.zip cc-cedict.zip ko-dic.zip
```

## [`index.html`](index.html)

Tokenizes text in the browser and shows the matches. Open <http://127.0.0.1:8000/examples/> after:

```sh
wasm-pack build wasm --release --target web
python -m http.server --bind 127.0.0.1 --directory wasm
```
