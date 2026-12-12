from dataclasses import dataclass
from enum import IntEnum
from os import PathLike
from typing import Sequence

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
        ...

    @classmethod
    def from_name(cls, name: str) -> 'Algorithm | None':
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

@dataclass(eq=False)
class Token:
    text: str
    start: int
    len: int

    def __eq__(self, other):
        ...
    __hash__ = None  # type: ignore[assignment]

@dataclass(frozen=True)
class MatchMode:
    kind: str
    threshold: float | None = None

    def __post_init__(self):
        ...

    @classmethod
    def exact(cls) -> 'MatchMode':
        ...

    @classmethod
    def fuzzy(cls, threshold: float) -> 'MatchMode':
        ...

    @classmethod
    def both(cls, threshold: float) -> 'MatchMode':
        ...

@dataclass(frozen=True)
class MatchResult:
    offset: int
    len: int
    score: float | None = None

    @property
    def kind(self) -> str:
        ...

def tokenize(text: str, algorithm: Algorithm, case_sensitive: bool) -> list[Token]:
    ...

def find_match(haystack: Sequence[Token], needle: Sequence[Token], algorithm: Algorithm, mode: MatchMode, permissive: bool) -> MatchResult | None:
    ...

def find_all_matches(haystack: Sequence[Token], needle: Sequence[Token], algorithm: Algorithm, mode: MatchMode, permissive: bool) -> list[MatchResult]:
    ...

def set_dictionary_path(algorithm: Algorithm, path: str | PathLike[str] | None) -> bool:
    ...

def set_dictionary_bundle(algorithm: Algorithm, bundle: bytes | None) -> bool:
    ...

def set_japanese_embedded_dictionary(kind: JapaneseDictionaryKind) -> bool:
    ...

__version__: str
class TokenizerError(Exception):
    algorithm: Algorithm
class NoTokenizerError(TokenizerError): ...
class NoDictionaryError(TokenizerError):
    cause: str
class UnknownAlgorithm(ValueError):
    value: int

