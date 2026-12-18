---
id: py/pytest-deprecated-yield-fixture
title: "@pytest.fixture, not yield_fixture"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PT020]
since: 0.5.0
---

`@pytest.yield_fixture` is written `@pytest.fixture`.

**Why:** `yield_fixture` is deprecated; `fixture` supports `yield` itself.

```snipe
match:
  kind: attribute
  regex: '^pytest\.yield_fixture$'
  inside: {kind: decorator, stopBy: end}
message:
  what: "`$$MATCH` is the deprecated spelling of `pytest.fixture`"
  why: "pytest deprecated `yield_fixture` in 6.2 because `pytest.fixture` supports `yield` itself, so the old name only adds a deprecation warning and can be removed in a later release"
  after_fix: "The decorator becomes `pytest.fixture`, which handles `yield` the same way; only the name changes and the fixture behaves as before"
fix: "pytest.fixture"
```

## Examples

### Python

#### Don't

```python
@pytest.yield_fixture
def db():
    yield connect()
```

#### Do

```python
@pytest.fixture
def db():
    yield connect()
```
