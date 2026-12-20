from concurrent.futures import ThreadPoolExecutor
import io
import math
import os
from pathlib import Path
import subprocess
import sys
import unittest
import zipfile

import language_tokenizer as lt


class ApiTests(unittest.TestCase):
    def test_algorithms(self):
        self.assertEqual(len(lt.Algorithm), 47)
        for algorithm in lt.Algorithm:
            self.assertEqual(lt.Algorithm.from_name(str(algorithm).lower()), algorithm)
            self.assertEqual(lt.Algorithm(int(algorithm)), algorithm)
            self.assertEqual(algorithm.name.replace("_", "").lower(), algorithm.canonical_name.lower())
            self.assertEqual(sum((algorithm.is_snowball(), algorithm.is_cjk(),
                                  algorithm.is_southeast_asian())), algorithm != lt.Algorithm.NONE)
        self.assertIsNone(lt.Algorithm.from_name("unknown"))
        self.assertIsNone(lt.Algorithm.from_name("englísh"))
        for value in (-2, 46, 1000):
            with self.assertRaises(lt.UnknownAlgorithm) as caught:
                lt.Algorithm(value)
            self.assertEqual(caught.exception.value, value)

    def test_tokenize(self):
        tokens = lt.tokenize("😀 cats CO₂", lt.Algorithm.ENGLISH, False)
        self.assertEqual(tokens, ["cat", "co2"])
        self.assertEqual([(t.start, t.len) for t in tokens], [(2, 4), (7, 3)])
        self.assertEqual(lt.Token("cat", 0, 3), lt.Token("cat", 99, 1))
        self.assertNotEqual(lt.Token("cat", 0, 3), 1)
        with self.assertRaises(TypeError):
            hash(lt.Token("cat", 0, 3))
        cased = lt.tokenize("Running Cats", lt.Algorithm.ENGLISH, True)
        self.assertEqual(cased, ["Run", "Cat"])
        tokens[0].text = "custom"
        self.assertEqual(tokens[0], "custom")
        self.assertEqual(lt.tokenize("", lt.Algorithm.ENGLISH, False), [])
        with self.assertRaises(UnicodeEncodeError):
            lt.tokenize("\ud800", lt.Algorithm.ENGLISH, False)
        with self.assertRaises(lt.NoTokenizerError) as caught:
            lt.tokenize("x", lt.Algorithm.NONE, False)
        self.assertEqual(caught.exception.algorithm, lt.Algorithm.NONE)
        self.assertTrue(lt.tokenize("ภาษาไทย", lt.Algorithm.THAI, False))

    def test_count(self):
        counts = lt.count("Don't stop. It's l'homme!", lt.Algorithm.NONE)
        self.assertEqual(counts, lt.Counts(4, 25, 22, 2, 1))
        self.assertEqual(lt.count("天安门", lt.Algorithm.CHINESE, lt.CjkMode.OFFICE).words, 3)
        with self.assertRaises(lt.UnknownAlgorithm):
            lt.count("x", 99)

    def test_haystack_answers_like_a_token_list(self):
        hay = [lt.Token("cat", 2, 3), lt.Token("cats", 7, 4), lt.Token("cat", 12, 3)]
        held = lt.Haystack(hay)
        args = (lt.Algorithm.ENGLISH, lt.MatchMode.exact(), False)
        for needle in ([lt.Token("cat", 0, 3)], [lt.Token("dog", 0, 3)]):
            self.assertEqual(lt.find_match(held, needle, *args), lt.find_match(hay, needle, *args))
            self.assertEqual(lt.find_all_matches(held, needle, *args), lt.find_all_matches(hay, needle, *args))

    def test_matching(self):
        hay = [lt.Token("cat", 2, 3), lt.Token("cats", 7, 4), lt.Token("cat", 12, 3)]
        needle = [lt.Token("cat", 0, 3)]
        args = (lt.Algorithm.ENGLISH, lt.MatchMode.exact(), False)
        exact = lt.find_match(hay, needle, *args)
        self.assertEqual(exact, lt.MatchResult(2, 3))
        self.assertEqual(exact.kind, "exact")
        self.assertIsNone(exact.score)
        self.assertEqual(lt.find_all_matches(hay, needle, *args),
                         [lt.MatchResult(2, 3), lt.MatchResult(12, 3)])
        fuzzy = lt.find_match(hay[1:], needle, lt.Algorithm.ENGLISH, lt.MatchMode.fuzzy(.7), False)
        self.assertEqual(fuzzy.kind, "fuzzy")
        self.assertAlmostEqual(fuzzy.score, .75)
        self.assertIsNotNone(lt.find_match(hay[1:], needle, lt.Algorithm.ENGLISH, lt.MatchMode.fuzzy(0.0), False))
        self.assertIsNone(lt.find_match(hay[1:2], needle, lt.Algorithm.ENGLISH, lt.MatchMode.fuzzy(1.0), False))
        both = lt.find_match(hay[1:], needle, lt.Algorithm.ENGLISH, lt.MatchMode.both(.7), False)
        self.assertEqual(both, lt.MatchResult(12, 3))
        self.assertIsNone(lt.find_match(hay, [], *args))
        self.assertEqual(lt.find_all_matches([], needle, *args), [])
        capital = [lt.Token("Cat", 0, 3)]
        self.assertIsNone(lt.find_match(capital, needle, *args))
        self.assertIsNotNone(lt.find_match(capital, needle, lt.Algorithm.ENGLISH, lt.MatchMode.exact(), True))
        self.assertIsNone(lt.find_match(needle, capital, lt.Algorithm.ENGLISH, lt.MatchMode.exact(), True))
        for offset in (-1, 2**32):
            with self.assertRaises(OverflowError):
                lt.find_match([lt.Token("cat", offset, 3)], needle, *args)
            with self.assertRaises(OverflowError):
                lt.find_match([lt.Token("cat", 0, offset)], needle, *args)
        for bad_args in (("invalid", None), ("exact", 0.5), ("fuzzy", None), ("both", None)):
            with self.assertRaises(ValueError):
                lt.MatchMode(*bad_args)
        for threshold in (-.1, 1.1, math.nan, math.inf):
            for constructor in (lt.MatchMode.fuzzy, lt.MatchMode.both):
                with self.assertRaises(ValueError):
                    constructor(threshold)

    def test_threads(self):
        def work(_):
            hay = lt.tokenize("Cats cats cats", lt.Algorithm.ENGLISH, False)
            return lt.find_all_matches(hay, [lt.Token("cat", 0, 3)], lt.Algorithm.ENGLISH,
                                       lt.MatchMode.exact(), False)
        expected = [lt.MatchResult(0, 4), lt.MatchResult(5, 4), lt.MatchResult(10, 4)]
        with ThreadPoolExecutor(max_workers=4) as executor:
            self.assertEqual(list(executor.map(work, range(16))), [expected] * 16)

    def test_dictionary_errors(self):
        empty_zip = io.BytesIO()
        with zipfile.ZipFile(empty_zip, "w"):
            pass
        empty_zip_bytes = empty_zip.getvalue()

        for algorithm in (lt.Algorithm.JAPANESE, lt.Algorithm.CHINESE, lt.Algorithm.KOREAN):
            self.assertTrue(lt.set_dictionary_path(algorithm, "missing-dictionary"))
            self.assertTrue(lt.set_dictionary_path(algorithm, Path("missing-dictionary")))
            with self.assertRaises(lt.NoDictionaryError) as caught:
                lt.tokenize("東京", algorithm, False)
            self.assertEqual(caught.exception.algorithm, algorithm)
            self.assertTrue(caught.exception.cause)
            self.assertTrue(lt.set_dictionary_path(algorithm, None))
            for payload in (b"not a ZIP", empty_zip_bytes):
                with self.assertRaises(lt.NoDictionaryError) as caught:
                    lt.set_dictionary_bundle(algorithm, payload)
                self.assertEqual(caught.exception.algorithm, algorithm)
                self.assertTrue(caught.exception.cause)
            self.assertTrue(lt.set_dictionary_bundle(algorithm, None))
        for non_cjk in (lt.Algorithm.ENGLISH, lt.Algorithm.THAI, lt.Algorithm.NONE):
            self.assertFalse(lt.set_dictionary_path(non_cjk, None))
            self.assertFalse(lt.set_dictionary_bundle(non_cjk, None))
        self.assertTrue(lt.set_japanese_embedded_dictionary(lt.JapaneseDictionaryKind.UNIDIC))

    def test_runtime_dictionaries(self):
        for name in ("JAPANESE", "CHINESE", "KOREAN"):
            directory = os.environ.get(f"LT_{name}_DICT_DIR")
            if not directory:
                self.skipTest("runtime dictionary fixture directories not supplied")
            for source in ("path", "bundle"):
                with self.subTest(language=name, source=source):
                    subprocess.run([sys.executable, str(Path(__file__).with_name("runtime_dictionary.py")),
                                    name, source, directory], check=True)


if __name__ == "__main__":
    unittest.main()
