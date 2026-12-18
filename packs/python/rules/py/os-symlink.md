---
id: py/os-symlink
title: "pathlib, not os.symlink"
languages: [python]
fix: suggest
fix_reason: "the result is a `Path` (or uses one), and `pathlib` must be imported; review code that expects a string"
stability: preview
ported_from: [ruff/PTH211]
since: 0.5.0
---

`os.symlink()` is written with `pathlib`: `Path.symlink_to`.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.symlink($P, $Q)'
message:
  what: "`os.symlink($P, $Q)` creates the link `$Q` pointing at `$P` through the `os` string API"
  why: "Path work split between `os` and `pathlib` is harder to read, and the argument order, target first, is easy to get backwards"
  after_fix: "`pathlib.Path($Q).symlink_to($P)` creates the same link; the receiver is the new link and the argument is its target, so check the two are the right way round, and import `pathlib`"
fix: 'pathlib.Path($Q).symlink_to($P)'
```

## Examples

### Python

#### Don't

```python
x = os.symlink("data/a.txt", "data/b.txt")
```

#### Do

```python
x = pathlib.Path("data/b.txt").symlink_to("data/a.txt")
```
