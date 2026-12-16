# WebAssembly tests

Run from the repository root.

| Suite | What it checks | Run |
| --- | --- | --- |
| [`node.rs`](node.rs) | The exported functions and the shape of their values. | `wasm-pack test --node wasm` |
| [`browser.rs`](browser.rs) | Character offsets in a browser. | `wasm-pack test --headless --chrome wasm` |
| [`node.mjs`](node.mjs) | The built Node.js package from JavaScript. | `wasm-pack build wasm --target nodejs --out-dir pkg-node && node wasm/tests/node.mjs` |
