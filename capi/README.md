# language-tokenizer-capi

C bindings for [language-tokenizer](..).

## Installation

You can get pre-built C bindings through [Releases](https://github.com/savannstm/marshal-rs/releases/latest).

To build it manually, you need [cargo-c](https://github.com/lu-zero/cargo-c).

```bash
cargo cinstall --release --prefix=/usr/local
```

Installs the shared and static libraries, header and a pkg-config file.

See the installed header for all functions and their ownership requirements.

## Usage

### Find a phrase and display the original text

With Snowball enabled, searching for `cat` also finds `cats`. Offsets count Unicode characters. This input is ASCII, so the offsets also work as byte indices here.

```c
#include <language_tokenizer.h>
#include <stdio.h>

int main(void) {
    const char *text = "The cats are sleeping";
    LtTokenList *words = NULL, *query = NULL;
    LtMatchResult hit;
    LtMatchMode mode = { LT_MATCH_MODE_KIND_EXACT, 0.0 };
    bool ok = lt_tokenize(text, LT_NUL_TERMINATED, LT_ALGORITHM_ENGLISH, false, &words) &&
              lt_tokenize("cat", LT_NUL_TERMINATED, LT_ALGORITHM_ENGLISH, false, &query) &&
              lt_find_match(lt_tokens_data(words), lt_tokens_len(words),
                            lt_tokens_data(query), lt_tokens_len(query),
                            LT_ALGORITHM_ENGLISH, mode, false, &hit);
    if (!ok) {
        fprintf(stderr, "%s\n", lt_last_error_message());
    } else if (hit.offset != LT_NO_MATCH) {
        fwrite(text + hit.offset, 1, hit.len, stdout); // cats
    }
    lt_tokens_free(query);
    lt_tokens_free(words);
    return ok ? 0 : 1;
}
```

### Segment Japanese text with a local dictionary

Build with `--no-default-features --features snowball,japanese-lindera` for both examples.
Configure the compiled dictionary before the first Japanese call.

```c
#include <language_tokenizer.h>
#include <stdio.h>

int main(void) {
    bool applied = false;
    if (!lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, "/path/to/ipadic-neologd", &applied) ||
        !applied) return 1;

    LtTokenList *tokens = NULL;
    if (!lt_tokenize("日本語の文章です", LT_NUL_TERMINATED, LT_ALGORITHM_JAPANESE, false, &tokens))
        return 1;
    const LtToken *items = lt_tokens_data(tokens);
    size_t count = lt_tokens_len(tokens);
    for (size_t index = 0; index < count; ++index) {
        fwrite(items[index].text, 1, items[index].text_len, stdout);
        putchar('\n');
    }
    lt_tokens_free(tokens);
    return 0;
}
```

See the [C test](tests/c_api.c) for more matching examples.

## License

Licensed under [WTFPL](https://www.wtfpl.net/).
