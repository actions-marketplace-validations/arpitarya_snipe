---
id: py/useless-return
title: "No return None at the end"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PLR1711]
since: 0.5.0
---

A bare `return` or `return None` as the last statement of a function is removed.

**Why:** Falling off the end returns `None` already.

```snipe
match:
  kind: return_statement
  regex: '^return(\s+None)?$'
  nthChild: {position: 1, reverse: true}
  follows: {regex: '.'}
  inside: {kind: block, inside: {kind: function_definition}}
message:
  what: "`$$MATCH` is the last statement of its function"
  why: "A function that runs off its end already returns `None`, so a final `return` or `return None` adds nothing and may make a reader look for an early exit"
  after_fix: "The statement is removed; the function still returns `None` at its end, so behaviour does not change"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
def save(x):
    store(x)
    return None
```

#### Do

```python
def save(x):
    store(x)
```
