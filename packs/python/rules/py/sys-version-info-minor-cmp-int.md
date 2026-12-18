---
id: py/sys-version-info-minor-cmp-int
title: "Compare the version tuple, not .minor with an int"
languages: [python]
fix: suggest
fix_reason: "assumes major version 3, which is what a minor-version test meant"
stability: preview
ported_from: [ruff/YTT204]
since: 0.5.0
---

`sys.version_info.minor >= N` is written `sys.version_info >= (3, N)` (Ruff also reports `<`, `>` and `<=`; those are left out).

**Why:** `sys.version_info.minor >= 7` is false on Python 4.0; compare the whole tuple.

```snipe
match:
  kind: comparison_operator
  pattern: sys.version_info.minor >= $N
constraints:
  N: {kind: integer}
message:
  what: "`sys.version_info.minor >= $N` looks at the minor number only"
  why: "The minor number resets with each major version, so `minor >= $N` is false on Python 4.0 even though that is newer than 3.$N"
  after_fix: "The test becomes `sys.version_info >= (3, $N)`, which compares the whole version; it assumes major version 3, which is what a minor test meant"
fix: 'sys.version_info >= (3, $N)'
```

## Examples

### Python

#### Don't

```python
if sys.version_info.minor >= 7:
    pass
```

#### Do

```python
if sys.version_info >= (3, 7):
    pass
```
