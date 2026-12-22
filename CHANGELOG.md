## 1.0.2

### Fixed

- The crates.io package now includes the Snowball sources required to build with the `snowball` feature.

## 1.0.1

### Fixed

- Esperanto `l'` tokens no longer land on the wrong characters or come out empty when a joiner or soft hyphen sits in the word.
- Irish words the stemmer skips, over 1000 bytes, no longer keep a hyphen in lowercase tokens, so they match the case-sensitive output.
- `count` no longer counts a sentence that starts inside a grapheme cluster, so sentences never outnumber characters.

## 1.0.0

### Changed

- Snowball is now built from source.
- C and WASM archives now include the Snowball license.
- Thai, Lao, Khmer and Burmese use ICU dictionary segmentation instead of LSTM.
- Segmenting Thai, Lao, Khmer and Burmese is about 90 times faster.
- Fuzzy matching of long non-ASCII tokens is up to 3.5 times faster.
- Snowball text is normalized with NFKC before it is segmented, so `CO₂` and `m²` match `CO2` and `m2`.

### Added

- `count` (feature `count`) returns word, character, sentence and paragraph counts, with Office-style or dictionary-based CJK words, in the C API (`lt_count`), WASM (`count`) and Python (`count`). Words split at spaces, as in Word and LibreOffice.
- C, Python and Wasm can search one tokenized text for many needles without copying it on every call: `lt_find_match_in`, `lt_find_all_matches_in`, `Haystack`.

### Fixed

- ICU segmentation no longer drops words that end in a combining mark, such as Hindi `किताबें` in Thai or Chinese text.
- Fuzzy matching no longer stalls on very long tokens. Tokens over 256 characters only match if equal.
- A dictionary bundle that unpacks to more than 2 GiB is rejected, so a malicious zip can't exhaust memory.
- Elided words (French `l'`, `jusqu'`, Italian `dell'`, `quest'`, Catalan `d'`, Yiddish `כ'`) are now tokens of their own instead of being dropped.
- `jusqu'à` no longer matches a bare `à`.
- Italian elisions `cos'`, `mezz'`, `nessun'`, `ciascun'`, `alcun'`, `qualcun'`, `buon'`, `grand'`, `dev'` and Portuguese `d'` are split too.
- Italian `E'` reads as `È`.
- Words such as `มาก` and `กรุงเทพมหานคร` are no longer split apart.
- Some Lao compounds (`ສະບາຍດີ`) are now one token.
- `İ` lowercases to `i` outside Turkish too, so `İstanbul` matches `Istanbul`.
- Catalan `l•l` reads as `l·l`.
- A combining mark after a space, such as in `hello \u{345}world`, is its own token, instead of one with the space in it.
- ICU no longer returns tokens with a space in them or one made of a lone `ʼ`, and splits words that U+202F joins.
- A stem or elided part with no letter in it is no longer a token; the word stays as written.
- A token no longer includes the space before it when the character after the space is one that normalization rewrites, such as Thai `ำ`.
- Lindera no longer returns a token that starts with the line break or space before a combining mark.
- Turkish case-sensitive tokens write `İ` for an `i` that the stemmer put in place of `ı` or `e`, so `LinkedIn` matches `linkedin` when matching permissively.
- Combining marks after standalone Hangul letters (`ㅋ`) are put in canonical order, so canonically equal texts give the same tokens.

### C API

- The dictionary setters exist in every build and report "not applied" without Lindera support, where they used to report an error.

### WASM

- The dictionary setters exist in every build and report "not applied" without Lindera support, where they used to report an error.

### Python

- Added Python bindings.
