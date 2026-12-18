---
id: py/os-path-samefile
title: "pathlib, not os.path.samefile"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH121]
since: 0.5.0
---

`os.path.samefile()` is written with `pathlib`: `Path.samefile`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.path.samefile($P, $Q)'
message:
  what: "`os.path.samefile($P, $Q)` compares `$P` and `$Q` through `os.path`"
  why: "Path work split between `os.path` and `pathlib` is harder to read, and the string form does not chain with other path operations"
  after_fix: "`pathlib.Path($P).samefile($Q)` gives the same boolean and raises on a missing file as before; `pathlib` must be imported"
fix: 'pathlib.Path($P).samefile($Q)'
```

## Examples

### Python

#### Don't

```python
x = os.path.samefile("data/a.txt", "data/b.txt")
```

#### Do

```python
x = pathlib.Path("data/a.txt").samefile("data/b.txt")
```
