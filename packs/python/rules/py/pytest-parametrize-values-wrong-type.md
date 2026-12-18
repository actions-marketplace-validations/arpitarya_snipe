---
id: py/pytest-parametrize-values-wrong-type
title: "parametrize values are a list"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PT007]
since: 0.5.0
---

The values of `@pytest.mark.parametrize` are a list, `[1, 2, 3]`, not a tuple. (Upstream also checks the type of each row; this rule checks the outer container.)

**Why:** One spelling across a test suite.

```snipe
match:
  kind: tuple
  pattern: $T
  nthChild: 2
  inside: {kind: argument_list, inside: {kind: call, has: {field: function, regex: '^pytest\.mark\.parametrize$'}}}
transform:
  I: { substring: { source: $T, startChar: 1, endChar: -1 } }
message:
  what: "`$T` gives the `parametrize` values as a tuple, not a list"
  why: "Both forms work, so this only makes the suite inconsistent: the same data is written two ways and readers cannot rely on one form"
  after_fix: "The brackets change to `[...]`; the same cases run in the same order, so behaviour is unchanged"
fix: "[$I]"
```

## Examples

### Python

#### Don't

```python
@pytest.mark.parametrize("n", (1, 2, 3))
def test_n(n):
    pass
```

#### Do

```python
@pytest.mark.parametrize("n", [1, 2, 3])
def test_n(n):
    pass
```
