---
id: py/os-path-commonprefix
title: "os.path.commonpath, not commonprefix"
languages: [python]
fix: suggest
fix_reason: "`commonpath` compares whole path components and raises on mixed absolute and relative paths"
stability: preview
ported_from: [ruff/RUF071]
since: 0.5.0
---

The common directory of paths is `os.path.commonpath`, not `os.path.commonprefix`.

**Why:** `commonprefix` compares characters: the common prefix of `/usr/lib` and `/usr/local` is `/usr/l`.

```snipe
match:
  pattern: os.path.commonprefix($$$A)
message:
  what: "`os.path.commonprefix` finds the shared prefix of paths by comparing characters (line $$LINE)"
  why: "It can cut in the middle of a name: the common prefix of `/usr/lib` and `/usr/local` is `/usr/l`, which is not a directory, so code that uses it as one goes wrong"
  after_fix: "`os.path.commonpath` compares whole path components and returns a real directory; it raises `ValueError` on a mix of absolute and relative paths, so check the inputs"
fix: "os.path.commonpath($$$A)"
```

## Examples

### Python

#### Don't

```python
root = os.path.commonprefix(paths)
```

#### Do

```python
root = os.path.commonpath(paths)
```
