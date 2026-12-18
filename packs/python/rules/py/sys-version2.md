---
id: py/sys-version2
title: "sys.version_info, not sys.version[2]"
languages: [python]
fix: suggest
fix_reason: "the value is the same on Python 3.0–3.9; from 3.10 it is the right minor version, where the slice was wrong"
stability: preview
ported_from: [ruff/YTT102]
since: 0.5.0
---

The minor version is read from `sys.version_info[1]`, not `sys.version[2]`.

**Why:** `sys.version[2]` is one character: `"1"` on Python 3.10.

```snipe
match:
  pattern: sys.version[2]
message:
  what: "`$$MATCH` reads the minor version as one character of a string"
  why: "A single character is the wrong digit on Python 3.10 and later, where `sys.version[2]` is `\"1\"`, so the minor version is read wrongly"
  after_fix: "`str(sys.version_info[1])` gives the same value on Python 3.0 to 3.9 and the right minor version from 3.10, where the index was wrong"
fix: 'str(sys.version_info[1])'
```

## Examples

### Python

#### Don't

```python
minor = sys.version[2]
```

#### Do

```python
minor = str(sys.version_info[1])
```
