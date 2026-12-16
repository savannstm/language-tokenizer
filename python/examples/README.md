# Python examples

Run from the repository root with the package [installed](../README.md#installation).

## [`basic.py`](basic.py)

Stems English text, finds the first and every match of a query, matches across capitalisation, then segments Japanese and Thai.

```sh
python python/examples/basic.py
```

## [`runtime_dictionaries.py`](runtime_dictionaries.py)

Chooses Lindera dictionaries at run time. `LT_JP_DICT`, `LT_ZH_DICT` and `LT_KO_DICT` each name a dictionary directory or ZIP archive.

```sh
LT_JP_DICT=/path/to/ipadic python python/examples/runtime_dictionaries.py
```
