# Examples

Run from the repository root.

## [`basic.rs`](basic.rs)

Stems English text, finds the first and every match of a query, matches across capitalisation, then segments Japanese and Thai with ICU.

```sh
cargo run --example basic --features snowball,japanese-icu,southeast-asian
```

## [`count.rs`](count.rs)

Counts the words, characters, sentences and paragraphs of English and Japanese text, then Japanese words by dictionary and Thai words.

```sh
cargo run --example count --features count,japanese-icu,southeast-asian
```

## [`runtime_dictionaries.rs`](runtime_dictionaries.rs)

Chooses Lindera dictionaries for Japanese, Chinese and Korean at run time: a compiled dictionary directory named by `LT_JP_DICT`, `LT_ZH_DICT` or `LT_KO_DICT`, or else the embedded Japanese one that `LT_JP_EMBED` picks (`ipadic`, `neologd` or `unidic`).

```sh
LT_JP_DICT=/path/to/ipadic cargo run --example runtime_dictionaries --features japanese-lindera,chinese-lindera,korean-lindera
cargo run --example runtime_dictionaries --features japanese-lindera-embed-ipadic,chinese-lindera-embed,korean-lindera-embed
```
