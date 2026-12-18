---
id: py/pytest-incorrect-mark-parentheses-style
title: "@pytest.mark.x, not @pytest.mark.x()"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PT023]
since: 0.5.0
---

A pytest mark with no arguments is written without empty parentheses.

**Why:** One style across the test suite.

```snipe
match:
  kind: call
  all:
  - has: {field: function, regex: ^pytest\.mark\.\w+$, pattern: $M}
  - has: {field: arguments, regex: ^\(\s*\)$}
  - inside: {kind: decorator}
message:
  what: "`$$MATCH` calls the mark `$M` with empty parentheses"
  why: "`@pytest.mark.slow` and `@pytest.mark.slow()` apply the same mark, so mixing the two spellings makes a suite inconsistent for no benefit"
  after_fix: "The mark is written without parentheses, as `$M`; the same mark is applied and only the spelling changes"
fix: $M
```

## Examples

### Python

#### Don't

```python
@pytest.mark.slow()
def test_big():
    pass
```

#### Do

```python
@pytest.mark.slow
def test_big():
    pass
```
