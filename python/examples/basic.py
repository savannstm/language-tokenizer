from language_tokenizer import Algorithm, MatchMode, find_match, tokenize

text = "The cats are sleeping"
haystack = tokenize(text, Algorithm.ENGLISH, False)
needle = tokenize("cats", Algorithm.ENGLISH, False)
match = find_match(haystack, needle, Algorithm.ENGLISH, MatchMode.exact(), False)
assert match is not None
print(text[match.offset:match.offset + match.len])
