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
| [`count`](count.rs) | `count` | Consistency of the counts of every BMP character, and the counts of the texts in `support/count_corpus.json` against those `LibreOffice` gave them (`support/count_reference.json`). The unit tests are in the crate. |
| [`fuzz`](fuzz.rs) | any | Randomized Unicode input, and with `-- --include-ignored` the long runs: every Unicode scalar, real sentences and web text, Unicode's conformance files, Snowball's word lists and expected stems, word boundaries against gold segmentations, and tokenizing time against text length. |

The long runs read these, all optional. `tests/corpora.sh <dir>` fetches the real text, the treebanks, Unicode's files and the word lists.

| Variable | Gives the `fuzz` suite |
| --- | --- |
| `LT_FUZZ_ITERS`, `LT_FUZZ_SEED` | Random inputs per algorithm, and their seed. The seed also picks which lines of the corpora are read. A failing run prints it. CI sets it to the run id. |
| `LT_ALGORITHMS` | The algorithms to run, such as `japanese,chinese`. All by default. |
| `LT_CORPUS_DIR` | The files of `tests/corpora.sh`: Tatoeba sentences (`<algorithm>.txt`) and web text (`<algorithm>.web.txt`), up to `LT_CORPUS_MAX_LINES` lines of each (default 20000, spread over the whole file); gold segmentations (`<name>.conllu`, `<name>.gold`), whose F1 must stay above the floors in `fuzz.rs`, with Lindera the floor of the dictionary in `LT_*_DICT_DIR`; and Unicode's conformance files (`unicode/`). |
| `LT_SNOWBALL_DATA_DIR`, `LT_SNOWBALL_MAX_WORDS` | A checkout of [snowball-data](https://github.com/snowballstem/snowball-data) at the commit that matches `3rdparty/snowball` (`corpora.sh` fetches it, and it is found in `LT_CORPUS_DIR` without this variable), gunzipped, and how many words per language to read (default 50000, 0 for all). |
| `LT_JAPANESE_DICT_DIR`, `LT_CHINESE_DICT_DIR`, `LT_KOREAN_DICT_DIR` | Runtime Lindera dictionaries. |

The random inputs are made of the entries of [`fuzz/dict/text.dict`](../fuzz/dict/text.dict), the dictionary of the AFL harness. [`support/oracle.rs`](support/oracle.rs) holds the checks every token and match must pass, which the harness includes. Text that has no apostrophes, such as real sentences, must also give each token again from its own slice.

To write `support/count_reference.json` again, run `libreoffice_counts.py` with the Python of `LibreOffice`, which has its `uno` module: `PYTHONPATH="<LibreOffice>/program" "<LibreOffice>/program/python" tests/libreoffice_counts.py tests/support/count_corpus.json tests/support/count_reference.json`.
