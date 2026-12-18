---
id: py/os-path-isabs
title: "pathlib, not os.path.isabs"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH117]
since: 0.5.0
---

`os.path.isabs()` is written with `pathlib`: `Path.is_absolute`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.path.isabs($P)'
message:
  what: "`os.path.isabs($P)` tests `$P` as a string through `os.path`"
  why: "Path work split between `os.path` and `pathlib` is harder to read, and the string form does not chain with other path operations"
  after_fix: "`pathlib.Path($P).is_absolute()` gives the same boolean for ordinary paths; `pathlib` must be imported"
fix: 'pathlib.Path($P).is_absolute()'
```

## Examples

### Python

#### Don't

```python
x = os.path.isabs("data/a.txt")
```

#### Do

```python
x = pathlib.Path("data/a.txt").is_absolute()
```
