---
id: py/os-mkdir
title: "pathlib, not os.mkdir"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH102]
since: 0.5.0
---

`os.mkdir()` is written with `pathlib`: `Path.mkdir`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.mkdir($P)'
message:
  what: "`os.mkdir($P)` creates `$P` through the `os` string API"
  why: "Path work split between `os` and `pathlib` is harder to read and the string result does not compose with other path calls"
  after_fix: "`pathlib.Path($P).mkdir()` creates the same directory and raises on the same errors; `pathlib` must be imported"
fix: 'pathlib.Path($P).mkdir()'
```

## Examples

### Python

#### Don't

```python
x = os.mkdir("data/a.txt")
```

#### Do

```python
x = pathlib.Path("data/a.txt").mkdir()
```
