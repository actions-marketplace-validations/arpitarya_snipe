---
id: py/pytest-warns-without-warning
title: "pytest.warns names a warning"
languages: [python]
fix: manual
fix_reason: "which warning the test expects is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PT029]
since: 0.5.0
---

`pytest.warns()` is given the warning class it expects.

**Why:** Without one the call fails, or on older pytest accepts any warning.

```snipe
match:
  kind: call
  all:
    - has: {field: function, regex: '^pytest\.warns$'}
    - has: {field: arguments, regex: '^\(\s*\)$'}
message:
  what: "`$$MATCH` names no warning"
  why: "`pytest.warns` needs the warning class to expect; called with none it fails with an error, or on older pytest accepts any warning, so the test checks nothing specific"
  after_fix: "Pass the warning class the code under test emits, such as `pytest.warns(DeprecationWarning)`; the test then checks for that warning, and which one is yours to decide"
```

## How to fix

1. Pass the warning class the code under test emits: `pytest.warns(DeprecationWarning)`.

## Examples

### Python

#### Don't

```python
with pytest.warns():
    old_api()
```

#### Do

```python
with pytest.warns(DeprecationWarning):
    old_api()
```
