"""Linguistic tokenization and token matching. Offsets count Unicode code points."""
from dataclasses import dataclass
from enum import IntEnum
from os import PathLike, fspath
from typing import Sequence

from . import _native
from ._native import (
    __version__, TokenizerError, NoTokenizerError, NoDictionaryError, UnknownAlgorithm,
)

__all__ = [
    "Algorithm", "JapaneseDictionaryKind", "CjkMode", "Counts", "Token", "MatchMode", "MatchResult",
    "TokenizerError", "NoTokenizerError", "NoDictionaryError", "UnknownAlgorithm",
    "Haystack", "tokenize", "count", "find_match", "find_all_matches", "set_dictionary_path",
    "set_dictionary_bundle", "set_japanese_embedded_dictionary", "__version__",
]

_ALGORITHMS = {entry[0]: entry[1:] for entry in _native.algorithms()}
_ALGORITHMS_BY_NAME = {metadata[0].lower(): value for value, metadata in _ALGORITHMS.items()}


_MATCH_KINDS = ("exact", "fuzzy", "both")


class Algorithm(IntEnum):
    NONE = -1
    ARABIC = 0
    ARMENIAN = 1
    BASQUE = 2
    CATALAN = 3
    CZECH = 4
    DANISH = 5
    DUTCH = 6
    DUTCH_PORTER = 7
    EARLY_MODERN_ENGLISH = 8
    ENGLISH = 9
    ESPERANTO = 10
    ESTONIAN = 11
    FINNISH = 12
    FRENCH = 13
    GERMAN = 14
    GREEK = 15
    HINDI = 16
    HUNGARIAN = 17
    INDONESIAN = 18
    IRISH = 19
    ITALIAN = 20
    LITHUANIAN = 21
    LOVINS = 22
    NEPALI = 23
    NORWEGIAN = 24
    PERSIAN = 25
    POLISH = 26
    PORTER = 27
    PORTUGUESE = 28
    ROMANIAN = 29
    RUSSIAN = 30
    SERBIAN = 31
    SESOTHO = 32
    SPANISH = 33
    SWEDISH = 34
    TAMIL = 35
    TURKISH = 36
    UKRAINIAN = 37
    YIDDISH = 38
    JAPANESE = 39
    CHINESE = 40
    KOREAN = 41
    THAI = 42
    BURMESE = 43
    LAO = 44
    KHMER = 45

    @classmethod
    def _missing_(cls, value):
        error = UnknownAlgorithm(f"unknown algorithm discriminant: {value!r}")
        error.value = value
        raise error

    @classmethod
    def from_name(cls, name: str) -> "Algorithm | None":
        if not name.isascii():
            return None
        value = _ALGORITHMS_BY_NAME.get(name.lower())
        return cls(value) if value is not None else None

    @property
    def canonical_name(self) -> str:
        return _ALGORITHMS[self.value][0]

    def __str__(self) -> str:
        return self.canonical_name

    def is_snowball(self) -> bool:
        return _ALGORITHMS[self.value][1]

    def is_cjk(self) -> bool:
        return _ALGORITHMS[self.value][2]

    def is_southeast_asian(self) -> bool:
        return _ALGORITHMS[self.value][3]


class JapaneseDictionaryKind(IntEnum):
    IPADIC = 0
    IPADIC_NEOLOGD = 1
    UNIDIC = 2


class CjkMode(IntEnum):
    """How `count` counts Chinese, Japanese and Korean words: `OFFICE` counts each Han character, hiragana and
    katakana as a word, like Word and LibreOffice, `DICTIONARY` uses the backend of the algorithm."""
    OFFICE = 0
    DICTIONARY = 1


@dataclass(frozen=True)
class Counts:
    words: int
    chars: int
    chars_no_spaces: int
    sentences: int
    paragraphs: int


@dataclass(eq=False)
class Token:
    text: str
    start: int
    len: int

    def __eq__(self, other):
        if isinstance(other, Token):
            return self.text == other.text
        if isinstance(other, str):
            return self.text == other
        return NotImplemented

    __hash__ = None


@dataclass(frozen=True)
class MatchMode:
    kind: str
    threshold: float | None = None

    def __post_init__(self):
        if self.kind not in _MATCH_KINDS:
            raise ValueError("invalid match mode")
        if self.kind == "exact":
            if self.threshold is not None:
                raise ValueError("exact mode has no threshold")
        elif self.threshold is None:
            raise ValueError("threshold must be a finite number in [0, 1]")
        else:
            _native.check_match_mode(_MATCH_KINDS.index(self.kind), self.threshold)

    @classmethod
    def exact(cls) -> "MatchMode":
        return cls("exact")

    @classmethod
    def fuzzy(cls, threshold: float) -> "MatchMode":
        return cls("fuzzy", threshold)

    @classmethod
    def both(cls, threshold: float) -> "MatchMode":
        return cls("both", threshold)


@dataclass(frozen=True)
class MatchResult:
    offset: int
    len: int
    score: float | None = None

    @property
    def kind(self) -> str:
        return "exact" if self.score is None else "fuzzy"


def _call(function, *args):
    try:
        return function(*args)
    except TokenizerError as error:
        if hasattr(error, "algorithm"):
            error.algorithm = Algorithm(error.algorithm)
        raise


def tokenize(text: str, algorithm: Algorithm, case_sensitive: bool) -> list[Token]:
    return [Token(*data) for data in _call(_native.tokenize, text, Algorithm(algorithm), case_sensitive)]


def count(text: str, algorithm: Algorithm, cjk_mode: CjkMode = CjkMode.OFFICE) -> Counts:
    return Counts(*_call(_native.count, text, Algorithm(algorithm), CjkMode(cjk_mode) == CjkMode.DICTIONARY))


def _matches(haystack, needle, algorithm, mode, permissive, all_matches):
    native = haystack._native if isinstance(haystack, Haystack) else _native.Haystack(haystack)
    return native.find_matches(needle, Algorithm(algorithm),
                               _MATCH_KINDS.index(mode.kind),
                               mode.threshold if mode.threshold is not None else 1.0,
                               permissive, all_matches)


class Haystack:
    """Tokens copied once, so that searching them for many needles doesn't copy them on every call.

    Pass it as the `haystack` of `find_match` and `find_all_matches`. It keeps the tokens as they were
    when it was created."""

    def __init__(self, tokens: Sequence[Token]):
        self._native = _native.Haystack(tokens)


def find_match(haystack: Sequence[Token] | Haystack, needle: Sequence[Token], algorithm: Algorithm,
               mode: MatchMode, permissive: bool) -> MatchResult | None:
    matches = _matches(haystack, needle, algorithm, mode, permissive, False)
    return MatchResult(*matches[0]) if matches else None


def find_all_matches(haystack: Sequence[Token] | Haystack, needle: Sequence[Token], algorithm: Algorithm,
                     mode: MatchMode, permissive: bool) -> list[MatchResult]:
    return [MatchResult(*data) for data in _matches(haystack, needle, algorithm, mode, permissive, True)]


def set_dictionary_path(algorithm: Algorithm, path: str | PathLike[str] | None) -> bool:
    return _native.set_dictionary_path(Algorithm(algorithm), None if path is None else fspath(path))


def set_dictionary_bundle(algorithm: Algorithm, bundle: bytes | None) -> bool:
    return _call(_native.set_dictionary_bundle, Algorithm(algorithm), bundle)


def set_japanese_embedded_dictionary(kind: JapaneseDictionaryKind) -> bool:
    return _native.set_japanese_embedded_dictionary(JapaneseDictionaryKind(kind))
