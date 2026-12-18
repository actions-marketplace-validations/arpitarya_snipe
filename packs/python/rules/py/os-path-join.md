---
id: py/os-path-join
title: "pathlib, not os.path.join"
languages: [python]
fix: suggest
fix_reason: "`pathlib` must be imported; the string is built the same way for ordinary paths"
stability: preview
ported_from: [ruff/PTH118]
since: 0.5.0
---

`os.path.join()` is written with `pathlib`: the `/` operator.

**Why:** `pathlib` keeps paths as objects, and its methods compose; mixing the two styles makes path code harder to read.

```snipe
match:
  pattern: 'os.path.join($P, $Q)'
message:
  what: "`os.path.join($P, $Q)` joins `$Q` onto `$P` as strings"
  why: "String joining with `os.path` does not chain with other path operations, and mixing it with `pathlib` makes path code harder to read"
  after_fix: "`str(pathlib.Path($P) / $Q)` builds the same string for ordinary paths; an absolute `$Q` replaces `$P` in both forms, and `pathlib` must be imported"
fix: 'str(pathlib.Path($P) / $Q)'
```

## Examples

### Python

#### Don't

```python
x = os.path.join("data/a.txt", "data/b.txt")
```

#### Do

```python
x = str(pathlib.Path("data/a.txt") / "data/b.txt")
```
