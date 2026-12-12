"""Run separately: successful dictionary loading freezes process-global state."""
import io
from pathlib import Path
import sys
import zipfile
import language_tokenizer as lt

name, source, directory = sys.argv[1:]
algorithm = lt.Algorithm[name]
assert lt.set_dictionary_path(algorithm, "missing-dictionary")
try:
    lt.tokenize("東京", algorithm, False)
except lt.NoDictionaryError:
    pass
else:
    raise AssertionError("missing dictionary loaded")
if source == "path":
    assert lt.set_dictionary_path(algorithm, Path(directory))
else:
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as archive:
        for path in Path(directory).iterdir():
            if path.is_file():
                archive.write(path, "dictionary/" + path.name)
    assert lt.set_dictionary_bundle(algorithm, buffer.getvalue())
assert lt.tokenize({"JAPANESE": "東京", "CHINESE": "北京", "KOREAN": "한국"}[name], algorithm, False)
assert not lt.set_dictionary_path(algorithm, None)
assert not lt.set_dictionary_bundle(algorithm, None)
if name == "JAPANESE":
    assert not lt.set_japanese_embedded_dictionary(lt.JapaneseDictionaryKind.IPADIC)
