# Tests

Run from the repository root. A C compiler is needed for Snowball.

```sh
cargo test --features snowball,japanese-icu,chinese-icu,southeast-asian
```

Add `--test <name>` to run one suite.

| Suite | Features | What it checks |
| --- | --- | --- |
| [`core`](core.rs) | any | Algorithm names, errors and the limits of the matcher. |
| [`snowball`](snowball.rs) | `snowball` | Stemming, normalization, offsets and matching across languages. |
| [`icu`](icu.rs) | `japanese-icu`, `chinese-icu`, `southeast-asian` | Segmentation and positions without a dictionary. |
| [`lindera`](lindera.rs) | `*-lindera`, `*-lindera-embed*`, `lindera-bundle` | Dictionary loading and segmentation, each case in its own process. |
| [`fuzz`](fuzz.rs) | any | Randomized Unicode input. Add `-- --include-ignored` for the long runs. |
