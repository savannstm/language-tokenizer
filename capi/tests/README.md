# C API tests

Run from the repository root.

```sh
cargo test -p language-tokenizer-capi --lib
```

[`c_api.c`](c_api.c) calls the built library from C11. Install the library with `cargo cinstall` (see the [C API README](../README.md#installation)), then:

```sh
cc -std=c11 capi/tests/c_api.c $(pkg-config --cflags --libs language_tokenizer) -o target/c_api
target/c_api
```
