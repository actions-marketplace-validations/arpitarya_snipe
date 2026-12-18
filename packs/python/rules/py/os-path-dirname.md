---
id: py/os-path-dirname
title: "pathlib, not os.path.dirname"
languages: [python]
fix: suggest
fix_reason: "`pathlib` must be imported; the string is built the same way for ordinary paths"
stability: preview
ported_from: [ruff/PTH120]
since: 0.5.0
---

`os.path.dirname()` is written with `pathlib`: `Path.parent`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.path.dirname($P)'
message:
  what: "`os.path.dirname($P)` takes the parent of `$P` as a string"
  why: "String slicing with `os.path` does not compose with other path operations, and mixing it with `pathlib` makes path code harder to read"
  after_fix: "`str(pathlib.Path($P).parent)` gives the parent directory; an ordinary path builds the same string, a bare filename gives `.` rather than an empty string, and `pathlib` must be imported"
fix: 'str(pathlib.Path($P).parent)'
```

## Examples

### Python

#### Don't

```python
x = os.path.dirname("data/a.txt")
```

#### Do

```python
x = str(pathlib.Path("data/a.txt").parent)
```
