#include <language_tokenizer/language_tokenizer.h>

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void die_last_error(const char* context) {
    fprintf(stderr, "%s failed (code=%u): %s\n", context, (unsigned)lt_last_error_code(), lt_last_error_message());
    exit(1);
}

static void print_tokens(const char* label, const LtToken* tokens, size_t count) {
    printf("%s (%zu tokens):\n", label, count);
    for (size_t i = 0; i < count; ++i) {
        printf(
            "  [%zu] text=\"%.*s\" start=%u len=%u\n",
            i,
            (int)tokens[i].text_len,
            tokens[i].text,
            tokens[i].start,
            tokens[i].len
        );
    }
}

int main(void) {
    LtAlgorithm english = LT_ALGORITHM_NONE;
    if (!lt_algorithm_from_name("english", LT_NUL_TERMINATED, &english)) {
        die_last_error("lt_algorithm_from_name");
    }

    const char* alg_name = NULL;
    size_t alg_name_len = 0;
    if (!lt_algorithm_name(english, &alg_name, &alg_name_len)) {
        die_last_error("lt_algorithm_name");
    }
    printf(
        "Resolved algorithm: %.*s (snowball=%d)\n",
        (int)alg_name_len,
        alg_name,
        lt_algorithm_is_snowball(english) ? 1 : 0
    );

    const char* haystack_text = "The quick brown foxes are jumping over the lazy dogs, and running quickly.";
    const char* needle_text = "run quick";

    LtTokenList* haystack_list = NULL;
    if (!lt_tokenize(haystack_text, LT_NUL_TERMINATED, english, false, &haystack_list)) {
        die_last_error("lt_tokenize(haystack)");
    }

    LtTokenList* needle_list = NULL;
    if (!lt_tokenize(needle_text, LT_NUL_TERMINATED, english, false, &needle_list)) {
        lt_tokens_free(haystack_list);
        die_last_error("lt_tokenize(needle)");
    }

    const LtToken* haystack = lt_tokens_data(haystack_list);
    size_t haystack_len = lt_tokens_len(haystack_list);
    const LtToken* needle = lt_tokens_data(needle_list);
    size_t needle_len = lt_tokens_len(needle_list);

    print_tokens("Haystack", haystack, haystack_len);
    print_tokens("Needle", needle, needle_len);

    LtMatchResult match;
    LtMatchMode both_mode = { LT_MATCH_MODE_KIND_BOTH, 0.75 };
    if (!lt_find_match(haystack, haystack_len, needle, needle_len, english, both_mode, false, &match)) {
        lt_tokens_free(needle_list);
        lt_tokens_free(haystack_list);
        die_last_error("lt_find_match");
    }

    if (match.offset != LT_NO_MATCH) {
        printf(
            "First match: kind=%s offset=%u len=%u score=%.3f\n",
            match.kind == LT_MATCH_KIND_EXACT ? "exact" : "fuzzy",
            match.offset,
            match.len,
            match.score
        );
    } else {
        printf("No match found for needle.\n");
    }

    /* Demonstrate LT_NO_MATCH sentinel cleanly on a missing term. */
    const LtToken missing_needle[] = {
        { .text = "nonexistentword", .text_len = LT_NUL_TERMINATED, .start = 0, .len = 15 },
    };
    LtMatchMode exact_mode = { LT_MATCH_MODE_KIND_EXACT, 0.0 };
    if (!lt_find_match(haystack, haystack_len, missing_needle, 1, english, exact_mode, false, &match)) {
        lt_tokens_free(needle_list);
        lt_tokens_free(haystack_list);
        die_last_error("lt_find_match(missing)");
    }
    assert(match.offset == LT_NO_MATCH);

    /* Find all occurrences of "fox" / "foxes" across the haystack. */
    LtTokenList* fox_needle_list = NULL;
    if (!lt_tokenize("fox", LT_NUL_TERMINATED, english, false, &fox_needle_list)) {
        lt_tokens_free(needle_list);
        lt_tokens_free(haystack_list);
        die_last_error("lt_tokenize(fox)");
    }

    LtMatchList* all_matches = NULL;
    if (!lt_find_all_matches(
            haystack,
            haystack_len,
            lt_tokens_data(fox_needle_list),
            lt_tokens_len(fox_needle_list),
            english,
            exact_mode,
            false,
            &all_matches
        )) {
        lt_tokens_free(fox_needle_list);
        lt_tokens_free(needle_list);
        lt_tokens_free(haystack_list);
        die_last_error("lt_find_all_matches");
    }

    size_t match_count = lt_matches_len(all_matches);
    const LtMatchResult* match_data = lt_matches_data(all_matches);
    printf("All matches for 'fox' (%zu):\n", match_count);
    for (size_t i = 0; i < match_count; ++i) {
        printf(
            "  [%zu] offset=%u len=%u score=%.3f\n",
            i,
            match_data[i].offset,
            match_data[i].len,
            match_data[i].score
        );
    }

    /* Verify error handling on invalid algorithm discriminant. */
    LtTokenList* bad_list = NULL;
    bool succeeded = lt_tokenize("hello", LT_NUL_TERMINATED, (LtAlgorithm)99, false, &bad_list);
    assert(!succeeded);
    assert(bad_list == NULL);
    assert(lt_last_error_code() == LT_ERROR_CODE_INVALID_ARGUMENT);
    printf("Expected error caught cleanly: %s\n", lt_last_error_message());
    lt_clear_error();
    assert(lt_last_error_code() == LT_ERROR_CODE_OK);

    lt_matches_free(all_matches);
    lt_tokens_free(fox_needle_list);
    lt_tokens_free(needle_list);
    lt_tokens_free(haystack_list);
    return 0;
}
