---
id: py/sys-version0
title: "sys.version_info[0], not sys.version[0]"
languages: [python]
fix: suggest
fix_reason: "the same string on every Python whose major version has one digit"
stability: preview
ported_from: [ruff/YTT301]
since: 0.5.0
---

The major version is read from `sys.version_info[0]`, not `sys.version[0]`.

**Why:** `sys.version[0]` is one character and would be `"1"` on a Python 10.

```snipe
match:
  pattern: sys.version[0]
message:
  what: "`$$MATCH` reads the major version as one character of a string"
  why: "One character stops being the major version once it has two digits, so Python 10 would read as `\"1\"`"
  after_fix: "`str(sys.version_info[0])` gives the same string on every Python whose major version has one digit; if the value is only compared, the `str` can be dropped by hand"
fix: 'str(sys.version_info[0])'
```

## Examples

### Python

#### Don't

```python
major = sys.version[0]
```

#### Do

```python
major = str(sys.version_info[0])
```
