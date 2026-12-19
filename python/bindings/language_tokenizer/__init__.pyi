from dataclasses import dataclass
from enum import IntEnum
from os import PathLike
from typing import Literal, Sequence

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
    def from_name(cls, name: str) -> 'Algorithm | None':
        """The algorithm with this name, ignoring case, or `None`."""
        ...

    @property
    def canonical_name(self) -> str:
        ...

    def __str__(self) -> str:
        ...

    def is_snowball(self) -> bool:
        ...

    def is_cjk(self) -> bool:
        ...

    def is_southeast_asian(self) -> bool:
        ...

class JapaneseDictionaryKind(IntEnum):
    IPADIC = 0
    IPADIC_NEOLOGD = 1
    UNIDIC = 2

class CjkMode(IntEnum):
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

    def __eq__(self, other: object) -> bool:
        ...
    __hash__ = None  # type: ignore[assignment]

@dataclass(frozen=True)
class MatchMode:
    kind: Literal["exact", "fuzzy", "both"]
    threshold: float | None = None

    @classmethod
    def exact(cls) -> 'MatchMode':
        """Only identical tokens match."""
        ...

    @classmethod
    def fuzzy(cls, threshold: float) -> 'MatchMode':
        """Match by similarity, at or above `threshold` in [0, 1]."""
        ...

    @classmethod
    def both(cls, threshold: float) -> 'MatchMode':
        """Exact matching with fuzzy fallback at `threshold` in [0, 1]."""
        ...

@dataclass(frozen=True)
class MatchResult:
    offset: int
    len: int
    score: float | None = None

    @property
    def kind(self) -> Literal["exact", "fuzzy"]:
        ...

def tokenize(text: str, algorithm: Algorithm, case_sensitive: bool) -> list[Token]:
    """Split `text` into normalized words. Raises `NoTokenizerError` or `NoDictionaryError`."""
    ...

def count(text: str, algorithm: Algorithm, cjk_mode: CjkMode = CjkMode.OFFICE) -> Counts:
    """Count words, characters, sentences and paragraphs. Raises `NoTokenizerError` or `NoDictionaryError`."""
    ...

class Haystack:
    """Tokens copied once, so that searching them for many needles doesn't copy them on every call."""

    def __init__(self, tokens: Sequence[Token]) -> None: ...


def find_match(haystack: Sequence[Token] | Haystack, needle: Sequence[Token], algorithm: Algorithm, mode: MatchMode, permissive: bool) -> MatchResult | None:
    """The first place `needle` appears in `haystack`, or `None`. Offsets count characters of the text."""
    ...

def find_all_matches(haystack: Sequence[Token] | Haystack, needle: Sequence[Token], algorithm: Algorithm, mode: MatchMode, permissive: bool) -> list[MatchResult]:
    """Every place `needle` appears in `haystack`, in order."""
    ...

def set_dictionary_path(algorithm: Algorithm, path: str | PathLike[str] | None) -> bool:
    """Use a compiled Lindera dictionary directory, before the language's first use. Returns whether it applied."""
    ...

def set_dictionary_bundle(algorithm: Algorithm, bundle: bytes | None) -> bool:
    """The same from the bytes of a zipped dictionary."""
    ...

def set_japanese_embedded_dictionary(kind: JapaneseDictionaryKind) -> bool:
    """Choose which embedded Japanese dictionary to fall back to."""
    ...

__version__: str
class TokenizerError(Exception):
    algorithm: Algorithm
class NoTokenizerError(TokenizerError): ...
class NoDictionaryError(TokenizerError):
    cause: str
class UnknownAlgorithm(ValueError):
    value: int

