---
id: py/pytest-use-fixtures-without-parameters
title: "No usefixtures() with nothing in it"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PT026]
since: 0.5.0
---

`@pytest.mark.usefixtures()` with no names is removed.

**Why:** It requests nothing.

```snipe
match:
  kind: decorator
  regex: '^@pytest\.mark\.usefixtures(\(\s*\))?$'
message:
  what: "`$$MATCH` requests no fixtures"
  why: "A `usefixtures` with no names requests nothing, so it does no work and suggests a fixture list that was forgotten"
  after_fix: "The decorator is removed; behaviour does not change, since it did nothing"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
@pytest.mark.usefixtures()
def test_x():
    pass
```

#### Do

```python
def test_x():
    pass
```
