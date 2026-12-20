# Python tests

Run from the repository root against an installed package.

```sh
maturin develop -m python/Cargo.toml --profile python-dev
python -m unittest discover -s python/tests
```

| Script | What it checks | Run |
| --- | --- | --- |
| [`test_api.py`](test_api.py) | The whole API, threads and dictionary errors. | Part of `unittest` above. |
| [`feature_smoke.py`](feature_smoke.py) | A custom build with few features. | `python python/tests/feature_smoke.py <none\|icu\|embedded\|system>` |
| [`runtime_dictionary.py`](runtime_dictionary.py) | Loading a dictionary at run time, which is fixed for the process. | `python python/tests/runtime_dictionary.py <JAPANESE\|CHINESE\|KOREAN> <path\|bundle> <directory>` |
| [`check_wheel.py`](check_wheel.py) | Wheel tags, contents and version. | `python python/tests/check_wheel.py <wheel directory>` |
