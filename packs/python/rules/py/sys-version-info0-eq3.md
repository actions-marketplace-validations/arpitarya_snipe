---
id: py/sys-version-info0-eq3
title: "sys.version_info >= (3,), not [0] == 3"
languages: [python]
fix: suggest
fix_reason: "`>=` also holds on a future Python 4, which is what the check means"
stability: preview
ported_from: [ruff/YTT201]
since: 0.5.0
---

`sys.version_info[0] == 3` is written `sys.version_info >= (3,)`.

**Why:** The equality is false on Python 4, which then takes the Python 2 branch.

```snipe
match:
  kind: comparison_operator
  pattern: sys.version_info[0] == 3
message:
  what: "`$$MATCH` tests for major version 3 by equality"
  why: "The equality is false on Python 4, which would then take the Python 2 branch of the code"
  after_fix: "The test becomes `sys.version_info >= (3,)`, which is also true on a future Python 4, as the check means; on every Python 3 release the result is the same"
fix: "sys.version_info >= (3,)"
```

## Examples

### Python

#### Don't

```python
PY3 = sys.version_info[0] == 3
```

#### Do

```python
PY3 = sys.version_info >= (3,)
```
