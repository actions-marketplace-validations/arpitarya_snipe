---
id: py/pytest-raises-without-exception
title: "pytest.raises names an exception"
languages: [python]
fix: manual
fix_reason: "which exception the test expects is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PT010]
since: 0.5.0
---

`pytest.raises()` is given the exception it expects.

**Why:** Without one, the call fails with a `TypeError` instead of testing anything.

```snipe
match:
  kind: call
  all:
    - has: {field: function, regex: '^pytest\.raises$'}
    - has: {field: arguments, regex: '^\(\s*\)$'}
message:
  what: "`$$MATCH` names no exception"
  why: "`pytest.raises` needs the exception class to expect; called with none it fails with a `TypeError` and tests nothing"
  after_fix: "Pass the exception class the code under test raises, such as `pytest.raises(ValueError)`; the test then checks for that exception, and which one is yours to decide"
```

## How to fix

1. Pass the exception class the code under test raises: `pytest.raises(ValueError)`.

## Examples

### Python

#### Don't

```python
with pytest.raises():
    parse("x")
```

#### Do

```python
with pytest.raises(ValueError):
    parse("x")
```
