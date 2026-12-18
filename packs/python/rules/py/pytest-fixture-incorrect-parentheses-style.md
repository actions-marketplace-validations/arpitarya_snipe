---
id: py/pytest-fixture-incorrect-parentheses-style
title: "@pytest.fixture, not @pytest.fixture()"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PT001]
since: 0.5.0
---

A fixture with no arguments is decorated `@pytest.fixture`, without empty parentheses.

**Why:** One style across the test suite; the parentheses add nothing.

```snipe
match:
  kind: call
  pattern: pytest.fixture()
  inside: {kind: decorator}
message:
  what: "`$$MATCH` has empty parentheses that add nothing"
  why: "`@pytest.fixture` and `@pytest.fixture()` define the same fixture, so mixing the two spellings makes the suite inconsistent for no benefit"
  after_fix: "The decorator is written `@pytest.fixture`; the fixture is the same and only the spelling changes"
fix: "pytest.fixture"
```

## Examples

### Python

#### Don't

```python
@pytest.fixture()
def db():
    return connect()
```

#### Do

```python
@pytest.fixture
def db():
    return connect()
```
