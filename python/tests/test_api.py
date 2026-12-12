from concurrent.futures import ThreadPoolExecutor
import math
import os
from pathlib import Path
import subprocess
import sys
import unittest

import language_tokenizer as lt


class ApiTests(unittest.TestCase):
    def test_algorithms(self):
        self.assertEqual(len(lt.Algorithm), 47)
        for algorithm in lt.Algorithm:
            self.assertEqual(lt.Algorithm.from_name(str(algorithm).lower()), algorithm)
            self.assertEqual(lt.Algorithm(int(algorithm)), algorithm)
            self.assertEqual(sum((algorithm.is_snowball(), algorithm.is_cjk(),
                                  algorithm.is_southeast_asian())), algorithm != lt.Algorithm.NONE)
        self.assertIsNone(lt.Algorithm.from_name("unknown"))
        for value in (-2, 46, 1000):
            with self.assertRaises(lt.UnknownAlgorithm) as caught:
                lt.Algorithm(value)
            self.assertEqual(caught.exception.value, value)

    def test_tokenize(self):
        tokens = lt.tokenize("😀 cats CO₂", lt.Algorithm.ENGLISH, False)
        self.assertEqual(tokens, ["cat", "co2"])
        self.assertEqual([(t.start, t.len) for t in tokens], [(2, 4), (7, 3)])
        self.assertEqual(lt.Token("cat", 0, 3), lt.Token("cat", 99, 1))
        tokens[0].text = "custom"
        self.assertEqual(tokens[0], "custom")
        self.assertEqual(lt.tokenize("", lt.Algorithm.ENGLISH, False), [])
        with self.assertRaises(UnicodeEncodeError):
            lt.tokenize("\ud800", lt.Algorithm.ENGLISH, False)
        with self.assertRaises(lt.NoTokenizerError) as caught:
            lt.tokenize("x", lt.Algorithm.NONE, False)
        self.assertEqual(caught.exception.algorithm, lt.Algorithm.NONE)
        self.assertTrue(lt.tokenize("ภาษาไทย", lt.Algorithm.THAI, False))

    def test_matching(self):
        hay = [lt.Token("cat", 2, 3), lt.Token("cats", 7, 4), lt.Token("cat", 12, 3)]
        needle = [lt.Token("cat", 0, 3)]
        args = (lt.Algorithm.ENGLISH, lt.MatchMode.exact(), False)
        self.assertEqual(lt.find_match(hay, needle, *args), lt.MatchResult(2, 3))
        self.assertEqual(lt.find_all_matches(hay, needle, *args),
                         [lt.MatchResult(2, 3), lt.MatchResult(12, 3)])
        fuzzy = lt.find_match(hay[1:], needle, lt.Algorithm.ENGLISH, lt.MatchMode.fuzzy(.7), False)
        self.assertEqual(fuzzy.kind, "fuzzy")
        self.assertAlmostEqual(fuzzy.score, .75)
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
        for algorithm in (lt.Algorithm.JAPANESE, lt.Algorithm.CHINESE, lt.Algorithm.KOREAN):
            self.assertTrue(lt.set_dictionary_path(algorithm, Path("missing-dictionary")))
            with self.assertRaises(lt.NoDictionaryError) as caught:
                lt.tokenize("東京", algorithm, False)
            self.assertEqual(caught.exception.algorithm, algorithm)
            self.assertTrue(caught.exception.cause)
            self.assertTrue(lt.set_dictionary_path(algorithm, None))
            with self.assertRaises(lt.NoDictionaryError):
                lt.set_dictionary_bundle(algorithm, b"not a ZIP")
            self.assertTrue(lt.set_dictionary_bundle(algorithm, None))
        self.assertFalse(lt.set_dictionary_path(lt.Algorithm.ENGLISH, None))
        self.assertFalse(lt.set_dictionary_bundle(lt.Algorithm.ENGLISH, None))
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
