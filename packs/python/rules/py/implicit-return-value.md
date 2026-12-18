---
id: py/implicit-return-value
title: "return None, not return, in a function that returns values"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/RET502]
since: 0.5.0
---

In a function that returns values elsewhere, a bare `return` is written `return None`.

**Why:** The explicit `None` shows the function's result on every path.

```snipe
match:
  kind: return_statement
  regex: '^return$'
  inside:
    kind: function_definition
    stopBy: {kind: function_definition}
    has: {stopBy: {kind: function_definition}, kind: return_statement, regex: '^return\s+\S', not: {regex: '^return\s+None$'}}
message:
  what: "This bare `return` is in a function that returns values elsewhere (line $$LINE)"
  why: "A reader of the bare `return` cannot tell whether `None` is meant or a value was forgotten, so the function's result on this path is unclear"
  after_fix: "`return None` replaces it; the function still returns `None` here, so only the intent is made visible"
fix: "return None"
```

## Examples

### Python

#### Don't

```python
def find(xs, k):
    if not xs:
        return
    return xs.index(k)
```

#### Do

```python
def find(xs, k):
    if not xs:
        return None
    return xs.index(k)
```
