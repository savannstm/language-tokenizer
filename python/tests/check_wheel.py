"""Check actual wheel tags, package contents and workspace version."""
from pathlib import Path
import re
import sys
import zipfile

wheels = list(Path(sys.argv[1]).glob("*.whl"))
assert len(wheels) == 1, wheels
wheel = wheels[0]
version = re.search(r'^version = "([^"]+)"', Path("Cargo.toml").read_text(), re.M)[1]
assert wheel.name.startswith(f"language_tokenizer-{version}-cp310-abi3-"), wheel
assert wheel.stem.rsplit("-", 1)[1] in {"win_amd64", "manylinux_2_28_x86_64", "musllinux_1_2_x86_64"}, wheel
with zipfile.ZipFile(wheel) as archive:
    names = archive.namelist()
    for filename in ("__init__.py", "__init__.pyi", "py.typed"):
        assert f"language_tokenizer/{filename}" in names, filename
    for license_name in ("LICENSE.txt", "SNOWBALL-LICENSE"):
        assert any(name.endswith("/licenses/" + license_name) for name in names), license_name
    metadata = archive.read(next(name for name in names if name.endswith(".dist-info/METADATA"))).decode()
    assert "Requires-Python: >=3.10" in metadata
