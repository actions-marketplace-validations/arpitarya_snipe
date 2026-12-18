---
id: py/os-path-exists
title: "pathlib, not os.path.exists"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH110]
since: 0.5.0
---

`os.path.exists()` is written with `pathlib`: `Path.exists`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.path.exists($P)'
message:
  what: "`os.path.exists($P)` tests `$P` through the `os.path` string API"
  why: "Path work split between `os.path` and `pathlib` is harder to read, and the string form does not chain with other path operations"
  after_fix: "`pathlib.Path($P).exists()` gives the same boolean; `pathlib` must be imported"
fix: 'pathlib.Path($P).exists()'
```

## Examples

### Python

#### Don't

```python
x = os.path.exists("data/a.txt")
```

#### Do

```python
x = pathlib.Path("data/a.txt").exists()
```
