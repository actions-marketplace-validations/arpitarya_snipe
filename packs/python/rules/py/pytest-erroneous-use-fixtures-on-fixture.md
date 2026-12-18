---
id: py/pytest-erroneous-use-fixtures-on-fixture
title: "No usefixtures mark on a fixture"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PT025]
since: 0.5.0
---

`@pytest.mark.usefixtures` is not put on a fixture.

**Why:** It has no effect there; a fixture requests other fixtures as parameters.

```snipe
match:
  kind: decorator
  regex: '^@pytest\.mark\.usefixtures\b'
  inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@pytest\.fixture\b'}}
message:
  what: "`$$MATCH` is placed on a fixture, where it is ignored"
  why: "`usefixtures` has no effect on a fixture function, so the fixtures it names are not set up for it, and the fixture runs without what its author thought it requested"
  after_fix: "The decorator is removed and behaviour does not change, since it did nothing; if the fixture needs the other fixture, add it as a parameter"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
@pytest.mark.usefixtures("db")
@pytest.fixture
def user():
    return make()
```

#### Do

```python
@pytest.fixture
def user():
    return make()
```
