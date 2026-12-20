# C API examples

With the library [installed](../README.md#installation), run these from `capi/`. See the [C17 build and run commands](../README.md#getting-started).

## [`basic.c`](basic.c)

Stems English text, finds the first and every match of a query, matches across capitalisation, then segments Japanese and Thai. The default build is enough.

```sh
cc -std=c17 examples/basic.c $(pkg-config --cflags --libs language_tokenizer) -o basic
./basic
```

## [`runtime_dictionaries.c`](runtime_dictionaries.c)

Chooses Lindera dictionaries at run time from `LT_JP_DICT`, `LT_ZH_DICT`, `LT_KO_DICT` or `LT_JP_EMBED`. Install the library with `--features japanese-lindera,chinese-lindera,korean-lindera` first.

```sh
cc -std=c17 examples/runtime_dictionaries.c $(pkg-config --cflags --libs language_tokenizer) -o runtime_dictionaries
./runtime_dictionaries
```
