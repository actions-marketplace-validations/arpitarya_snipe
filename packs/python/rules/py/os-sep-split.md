---
id: py/os-sep-split
title: "Path.parts, not split(os.sep)"
languages: [python]
fix: manual
fix_reason: "the code moves to `pathlib`, whose objects and methods differ from the strings it used"
fix_exception: restructure
stability: preview
ported_from: [ruff/PTH206]
since: 0.5.0
---

`p.split(os.sep)` is written `Path(p).parts`.

**Why:** `pathlib` keeps paths as objects with their own operations, one API instead of several string functions.

```snipe
match:
  kind: call
  all:
    - has: {field: function, regex: '\.split$'}
    - has: {field: arguments, has: {nthChild: 1, regex: '^os\.sep$'}}
message:
  what: "`$$MATCH` splits a path on the separator as a string"
  why: "Splitting on `os.sep` mishandles repeated separators, a drive prefix and the other separator on Windows, where `pathlib` already knows the platform's rules"
  after_fix: "Rewrite with `Path(p).parts`, importing `pathlib.Path`; it returns a tuple, not a list, and an absolute path starts with its root rather than an empty string"
```

## How to fix

1. Rewrite it with `Path(p).parts`, importing `pathlib.Path`.

## Examples

### Python

#### Don't

```python
parts = path.split(os.sep)
```

#### Do

```python
parts = Path(path).parts
```
