---
id: py/os-path-basename
title: "pathlib, not os.path.basename"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH119]
since: 0.5.0
---

`os.path.basename()` is written with `pathlib`: `Path.name`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.path.basename($P)'
message:
  what: "`os.path.basename($P)` takes the last part of `$P` as a string"
  why: "String slicing with `os.path` does not compose with other path operations, and mixing it with `pathlib` makes path code harder to read"
  after_fix: "`pathlib.Path($P).name` gives the final component; a path ending in a slash yields the last directory name instead of an empty string, and `pathlib` must be imported"
fix: 'pathlib.Path($P).name'
```

## Examples

### Python

#### Don't

```python
x = os.path.basename("data/a.txt")
```

#### Do

```python
x = pathlib.Path("data/a.txt").name
```
