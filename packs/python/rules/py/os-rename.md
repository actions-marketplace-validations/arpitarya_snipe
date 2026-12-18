---
id: py/os-rename
title: "pathlib, not os.rename"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH104]
since: 0.5.0
---

`os.rename()` is written with `pathlib`: `Path.rename`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.rename($P, $Q)'
message:
  what: "`os.rename($P, $Q)` moves `$P` to `$Q` through the `os` string API"
  why: "Path work split between `os` and `pathlib` is harder to read, and the string form does not chain with other path operations"
  after_fix: "`pathlib.Path($P).rename($Q)` renames the same way but returns the new `Path` instead of `None` (Python 3.8+); `pathlib` must be imported"
fix: 'pathlib.Path($P).rename($Q)'
```

## Examples

### Python

#### Don't

```python
x = os.rename("data/a.txt", "data/b.txt")
```

#### Do

```python
x = pathlib.Path("data/a.txt").rename("data/b.txt")
```
