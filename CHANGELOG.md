## 1.0.0 [Unreleased]

### Changed

- Snowball is now built from source.
- Thai, Lao, Khmer and Burmese use ICU dictionary segmentation instead of LSTM.
- Segmenting Thai, Lao, Khmer and Burmese is about 90 times faster.
- Fuzzy matching of long non-ASCII tokens is up to 3.5 times faster.
- Snowball text is normalized with NFKC before it is segmented, so `CO₂` and `m²` match `CO2` and `m2`.

### Added

- C, Python and Wasm can search one tokenized text for many needles without copying it on every call: `lt_find_match_in`, `lt_find_all_matches_in`, `Haystack`.

### Fixed

- ICU segmentation no longer drops words that end in a combining mark, such as Hindi `किताबें` in Thai or Chinese text.
- Fuzzy matching no longer stalls on very long tokens. Tokens over 256 characters only match if equal.
- A dictionary bundle that unpacks to more than 2 GiB is rejected, so a malicious zip can't exhaust memory.
- Elided words (French `l'`, `jusqu'`, Italian `dell'`, `quest'`, Catalan `d'`, Yiddish `כ'`) are now tokens of their own instead of being dropped.
- Elided words have their own positions.
- `jusqu'à` no longer matches a bare `à`.
- Italian elisions `cos'`, `mezz'`, `nessun'`, `ciascun'`, `alcun'`, `qualcun'`, `buon'`, `grand'`, `dev'` and Portuguese `d'` are split too.
- Italian `E'` reads as `È`.
- Words such as `มาก` and `กรุงเทพมหานคร` are no longer split apart.
- Some Lao compounds (`ສະບາຍດີ`) are now one token.
- `İ` lowercases to `i` outside Turkish too, so `İstanbul` matches `Istanbul`.
- Catalan `l•l` reads as `l·l`.

### C API

- The dictionary setters exist in every build and report "not applied" without Lindera support, where they used to report an error.

### WASM

- The dictionary setters exist in every build and report "not applied" without Lindera support, where they used to report an error.

### Python

- Added Python bindings.
