/* Choose Lindera dictionaries for Japanese, Chinese and Korean at run time: the directory named by
 * LT_JP_DICT, LT_ZH_DICT or LT_KO_DICT, or else the embedded Japanese one that LT_JP_EMBED picks (`ipadic`,
 * `neologd` or `unidic`). Needs a library built with the `*-lindera` features. */

#include <language_tokenizer/language_tokenizer.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void show(const char* label, const char* text, LtAlgorithm algorithm) {
    LtTokenList* tokens = NULL;
    if (!lt_tokenize(text, LT_NUL_TERMINATED, algorithm, false, &tokens)) {
        printf("%s failed: %s\n", label, lt_last_error_message());
        return;
    }
    printf("%s tokens:", label);
    for (size_t index = 0; index < lt_tokens_len(tokens); index++)
        printf(" %s", lt_tokens_data(tokens)[index].text);
    printf("\n");
    lt_tokens_free(tokens);
}

static bool use_directory(LtAlgorithm algorithm, const char* variable) {
    const char* directory = getenv(variable);
    if (!directory)
        return false;
    bool applied = false;
    if (lt_set_dictionary_path(algorithm, directory, &applied))
        printf("Applied %s: %s\n", variable, applied ? "yes" : "no");
    else
        printf("Failed to apply %s: %s\n", variable, lt_last_error_message());
    return true;
}

int main(void) {
    if (!use_directory(LT_ALGORITHM_JAPANESE, "LT_JP_DICT")) {
        const char* name = getenv("LT_JP_EMBED");
        LtJapaneseDictionaryKind kind = LT_JAPANESE_DICTIONARY_KIND_IPADIC;
        if (name && strcmp(name, "neologd") == 0)
            kind = LT_JAPANESE_DICTIONARY_KIND_IPADIC_NEOLOGD;
        else if (name && strcmp(name, "unidic") == 0)
            kind = LT_JAPANESE_DICTIONARY_KIND_UNIDIC;
        bool applied = false;
        if (lt_set_japanese_embedded_dictionary(kind, &applied))
            printf("Selected embedded Japanese dictionary: %s\n", applied ? "yes" : "no");
    }
    use_directory(LT_ALGORITHM_CHINESE, "LT_ZH_DICT");
    use_directory(LT_ALGORITHM_KOREAN, "LT_KO_DICT");

    show("Japanese", "東京都に住んでいます。", LT_ALGORITHM_JAPANESE);
    show("Chinese", "我在北京学习中文。", LT_ALGORITHM_CHINESE);
    show("Korean", "서울역에서 기차를 탔습니다.", LT_ALGORITHM_KOREAN);
    return 0;
}
