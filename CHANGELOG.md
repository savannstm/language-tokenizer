## 1.0.0 [Unreleased]

### Added

- Added Python bindings.

### Changed

- Snowball is now built from source.
- Thai, Lao, Khmer and Burmese use ICU dictionary segmentation instead of LSTM.
- Segmenting Thai, Lao, Khmer and Burmese is about 90 times faster.
- Snowball text is normalized with NFKC before it is segmented, so `CO₂` and `m²` match `CO2` and `m2`.

### Fixed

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
