"""Exercise custom-build behavior against an installed wheel."""
import sys
import language_tokenizer as lt

configuration = sys.argv[1]
if configuration == "none":
    for algorithm in lt.Algorithm:
        try:
            lt.tokenize("text", algorithm, False)
        except lt.NoTokenizerError:
            pass
        else:
            raise AssertionError(algorithm)
    assert not lt.set_dictionary_path(lt.Algorithm.JAPANESE, None)
    assert not lt.set_dictionary_bundle(lt.Algorithm.JAPANESE, None)
    assert not lt.set_japanese_embedded_dictionary(lt.JapaneseDictionaryKind.IPADIC)
elif configuration == "icu":
    assert lt.tokenize("東京", lt.Algorithm.JAPANESE, False)
    assert lt.tokenize("北京", lt.Algorithm.CHINESE, False)
    assert not lt.set_dictionary_path(lt.Algorithm.JAPANESE, None)
elif configuration == "embedded":
    assert lt.set_japanese_embedded_dictionary(lt.JapaneseDictionaryKind.IPADIC)
    assert lt.tokenize("東京", lt.Algorithm.JAPANESE, False)
    assert not lt.set_japanese_embedded_dictionary(lt.JapaneseDictionaryKind.IPADIC)
    assert not lt.set_dictionary_path(lt.Algorithm.JAPANESE, None)
elif configuration == "system":
    assert lt.tokenize("cats", lt.Algorithm.ENGLISH, False) == ["cat"]
else:
    raise AssertionError(configuration)
