/* Stem English text, find the first and every match of a query, match across capitalisation, then segment
 * Japanese and Thai with ICU. */

#include <language_tokenizer/language_tokenizer.h>

#include <stdio.h>

static LtTokenList* tokenize(const char* text, LtAlgorithm algorithm, bool case_sensitive) {
    LtTokenList* tokens = NULL;
    if (!lt_tokenize(text, LT_NUL_TERMINATED, algorithm, case_sensitive, &tokens))
        fprintf(stderr, "%s\n", lt_last_error_message());
    return tokens;
}

static bool
find(const LtTokenList* haystack, const LtTokenList* needle, LtMatchMode mode, bool permissive, LtMatchResult* hit) {
    return lt_find_match(
        lt_tokens_data(haystack),
        lt_tokens_len(haystack),
        lt_tokens_data(needle),
        lt_tokens_len(needle),
        LT_ALGORITHM_ENGLISH,
        mode,
        permissive,
        hit
    );
}

static void print_tokens(const char* label, const LtTokenList* tokens) {
    printf("%s:", label);
    for (size_t index = 0; index < lt_tokens_len(tokens); index++) {
        const LtToken* token = &lt_tokens_data(tokens)[index];
        printf(" %s(%u+%u)", token->text, token->start, token->len);
    }
    printf("\n");
}

int main(void) {
    const LtMatchMode exact = { LT_MATCH_MODE_KIND_EXACT, 0.0 };
    const LtMatchMode both = { LT_MATCH_MODE_KIND_BOTH, 0.75 };

    /* 1. Stemmed matching. */
    const char text[] = "The quick brown foxes are jumping quickly over lazy dogs.";
    LtTokenList* haystack = tokenize(text, LT_ALGORITHM_ENGLISH, false);
    LtTokenList* needle = tokenize("jump quick", LT_ALGORITHM_ENGLISH, false);
    LtMatchResult hit;
    bool ok = haystack && needle && find(haystack, needle, both, false, &hit) && hit.offset != LT_NO_MATCH;
    if (ok) {
        print_tokens("English tokens", haystack);
        /* Character offsets are byte offsets for this ASCII input. */
        printf("Matched \"%.*s\"\n", (int)hit.len, text + hit.offset);
    }
    lt_tokens_free(needle);
    lt_tokens_free(haystack);

    LtTokenList* cased = tokenize("Running Foxes", LT_ALGORITHM_ENGLISH, true);
    LtTokenList* lower = tokenize("running foxes", LT_ALGORITHM_ENGLISH, true);
    ok = ok && cased && lower && find(cased, lower, exact, false, &hit) && hit.offset == LT_NO_MATCH &&
         find(cased, lower, exact, true, &hit) && hit.offset != LT_NO_MATCH;
    lt_tokens_free(lower);
    lt_tokens_free(cased);

    /* 2. Every match, with a fuzzy fallback. */
    LtTokenList* many = tokenize("color colour colr", LT_ALGORITHM_ENGLISH, false);
    LtTokenList* target = tokenize("color", LT_ALGORITHM_ENGLISH, false);
    LtMatchList* matches = NULL;
    const LtMatchMode close = { LT_MATCH_MODE_KIND_BOTH, 0.8 };
    ok = ok && many && target &&
         lt_find_all_matches(
             lt_tokens_data(many),
             lt_tokens_len(many),
             lt_tokens_data(target),
             lt_tokens_len(target),
             LT_ALGORITHM_ENGLISH,
             close,
             false,
             &matches
         );
    for (size_t index = 0; ok && index < lt_matches_len(matches); index++) {
        const LtMatchResult* match = &lt_matches_data(matches)[index];
        printf(
            "Match at %u+%u, %s\n",
            match->offset,
            match->len,
            match->kind == LT_MATCH_KIND_EXACT ? "exact" : "fuzzy"
        );
    }
    lt_matches_free(matches);
    lt_tokens_free(target);
    lt_tokens_free(many);

    /* 3. LT_ALGORITHM_NONE has no tokenizer. */
    LtTokenList* none = NULL;
    ok = ok && !lt_tokenize("hello", LT_NUL_TERMINATED, LT_ALGORITHM_NONE, false, &none) &&
         lt_last_error_code() == LT_ERROR_CODE_NO_TOKENIZER;
    printf("No algorithm: %s\n", lt_last_error_message());

    /* 4. ICU segmentation of Japanese and Thai. */
    const char* samples[] = { "東京駅で新しい本を買いました。", "ภาษาไทยใช้งานได้ดี" };
    const LtAlgorithm languages[] = { LT_ALGORITHM_JAPANESE, LT_ALGORITHM_THAI };
    for (int index = 0; index < 2; index++) {
        LtTokenList* words = tokenize(samples[index], languages[index], false);
        if (words)
            print_tokens(index ? "Thai tokens" : "Japanese tokens", words);
        lt_tokens_free(words);
    }

    return ok ? 0 : 1;
}
