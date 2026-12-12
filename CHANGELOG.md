## 1.0.0 [Unreleased]

- Added Python bindings.
- Snowball is now built from source.
- A dictionary bundle that unpacks to more than 2 GiB is rejected, so a malicious zip can't exhaust memory.
- Elided words (French `l'`, `jusqu'`, Italian `dell'`, `quest'`, Catalan `d'`, Yiddish `כ'`) are now tokens of their own with their own positions, instead of being dropped: `jusqu'à` no longer matches a bare `à`.
- Italian elisions `cos'`, `mezz'`, `nessun'`, `ciascun'`, `alcun'`, `qualcun'`, `buon'`, `grand'`, `dev'` and Portuguese `d'` are split too, and Italian `E'` reads as `È`.
- Thai, Lao, Khmer and Burmese use ICU dictionary segmentation instead of LSTM: words such as `มาก` and `กรุงเทพมหานคร` are no longer split apart, and segmenting is about 90 times faster. Some Lao compounds (`ສະບາຍດີ`) are now one token.
- Snowball text is normalized with NFKC before it is segmented, so `CO₂` and `m²` match `CO2` and `m2`, and every token points at its own characters.
- `İ` lowercases to `i` outside Turkish too, so `İstanbul` matches `Istanbul`.
- Catalan `l•l` reads as `l·l`.
- Documented known limitations of the upstream stemmers, dictionaries and segmenters in the README.
