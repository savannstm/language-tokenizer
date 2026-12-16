"""Choose Lindera dictionaries for Japanese, Chinese and Korean at run time: the directory or ZIP archive named
by LT_JP_DICT, LT_ZH_DICT or LT_KO_DICT, or else the embedded Japanese one that LT_JP_EMBED picks (`ipadic`,
`neologd` or `unidic`)."""
import os
from pathlib import Path

from language_tokenizer import (
    Algorithm,
    JapaneseDictionaryKind,
    TokenizerError,
    set_dictionary_bundle,
    set_dictionary_path,
    set_japanese_embedded_dictionary,
    tokenize,
)


def configure(algorithm: Algorithm, variable: str) -> bool:
    path = os.environ.get(variable)
    if path is None:
        return False
    if path.lower().endswith(".zip"):
        applied = set_dictionary_bundle(algorithm, Path(path).read_bytes())
    else:
        applied = set_dictionary_path(algorithm, path)
    print(f"Applied {variable}: {applied}")
    return True


if not configure(Algorithm.JAPANESE, "LT_JP_DICT"):
    kind = {
        "neologd": JapaneseDictionaryKind.IPADIC_NEOLOGD,
        "unidic": JapaneseDictionaryKind.UNIDIC,
    }.get(os.environ.get("LT_JP_EMBED", ""), JapaneseDictionaryKind.IPADIC)
    print(f"Selected embedded Japanese dictionary: {set_japanese_embedded_dictionary(kind)}")
configure(Algorithm.CHINESE, "LT_ZH_DICT")
configure(Algorithm.KOREAN, "LT_KO_DICT")

for algorithm, text in (
    (Algorithm.JAPANESE, "東京都に住んでいます。"),
    (Algorithm.CHINESE, "我在北京学习中文。"),
    (Algorithm.KOREAN, "서울역에서 기차를 탔습니다."),
):
    try:
        print(f"{algorithm} tokens:", [token.text for token in tokenize(text, algorithm, False)])
    except TokenizerError as error:
        print(f"{algorithm} failed:", error)
