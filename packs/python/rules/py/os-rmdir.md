---
id: py/os-rmdir
title: "pathlib, not os.rmdir"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH106]
since: 0.5.0
---

`os.rmdir()` is written with `pathlib`: `Path.rmdir`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.rmdir($P)'
message:
  what: "`os.rmdir($P)` removes the directory `$P` through the `os` string API"
  why: "Path work split between `os` and `pathlib` is harder to read, and the string form does not chain with other path operations"
  after_fix: "`pathlib.Path($P).rmdir()` removes the same empty directory and raises on the same errors; `pathlib` must be imported"
fix: 'pathlib.Path($P).rmdir()'
```

## Examples

### Python

#### Don't

```python
x = os.rmdir("data/a.txt")
```

#### Do

```python
x = pathlib.Path("data/a.txt").rmdir()
```
