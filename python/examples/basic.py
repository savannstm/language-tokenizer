"""Stem English text, find the first and every match of a query, match across capitalisation, then segment
Japanese and Thai."""
from language_tokenizer import (
    Algorithm,
    MatchMode,
    TokenizerError,
    find_all_matches,
    find_match,
    tokenize,
)

english = Algorithm.ENGLISH

# 1. Stemmed matching. Offsets count characters of the input.
text = "The quick brown foxes are jumping quickly over lazy dogs."
haystack = tokenize(text, english, False)
print("English tokens:", [token.text for token in haystack])
hit = find_match(haystack, tokenize("jump quick", english, False), english, MatchMode.both(0.75), False)
assert hit is not None
print("Matched", text[hit.offset:hit.offset + hit.len])

cased = tokenize("Running Foxes", english, True)
lower = tokenize("running foxes", english, True)
assert find_match(cased, lower, english, MatchMode.exact(), False) is None
print("Permissive case match:", find_match(cased, lower, english, MatchMode.exact(), True))

# 2. Every match, with a fuzzy fallback.
many = tokenize("color colour colr", english, False)
target = tokenize("color", english, False)
print("All matches:", find_all_matches(many, target, english, MatchMode.both(0.8), False))

# 3. `Algorithm.NONE` has no tokenizer.
try:
    tokenize("hello", Algorithm.NONE, False)
except TokenizerError as error:
    print("No algorithm:", error)

# 4. Japanese needs a Lindera dictionary in the wheels, so it may fail here. Thai uses ICU.
for language, sample in (
    (Algorithm.JAPANESE, "東京駅で新しい本を買いました。"),
    (Algorithm.THAI, "ภาษาไทยใช้งานได้ดี"),
):
    try:
        print(f"{language} tokens:", [token.text for token in tokenize(sample, language, False)])
    except TokenizerError as error:
        print(f"{language} skipped:", error)
