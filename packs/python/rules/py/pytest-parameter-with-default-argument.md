---
id: py/pytest-parameter-with-default-argument
title: "No default values on a test function"
languages: [python]
fix: manual
fix_reason: "whether the value belongs in a fixture or in `parametrize` is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PT028]
since: 0.5.0
---

A test function's parameter has no default value.

**Why:** pytest does not treat a parameter with a default as a fixture, so the default is always used and a fixture of that name is silently ignored.

```snipe
match:
  any:
    - kind: default_parameter
    - kind: typed_default_parameter
  inside:
    kind: parameters
    inside: {kind: function_definition, has: {field: name, regex: '^test'}}
message:
  what: "The test parameter `$$MATCH` has a default value"
  why: "pytest does not treat a parameter with a default as a fixture, so the default is always used and a fixture with the same name is silently ignored"
  after_fix: "You drop the default and supply the value from a fixture or `parametrize`; pytest then passes that value, so the test runs with it and not the old default, and you choose which source"
```

## How to fix

1. Drop the default and provide the value with a fixture or with `@pytest.mark.parametrize`.

## Examples

### Python

#### Don't

```python
def test_limit(n=10):
    assert take(n)
```

#### Do

```python
@pytest.mark.parametrize("n", [10])
def test_limit(n):
    assert take(n)
```
