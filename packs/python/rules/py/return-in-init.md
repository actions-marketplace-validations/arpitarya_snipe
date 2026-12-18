---
id: py/return-in-init
title: "No return value in __init__"
languages: [python]
fix: suggest
fix_reason: "the value is dropped; it was never usable, since returning one raises TypeError"
stability: preview
ported_from: [ruff/PLE0101]
since: 0.5.0
---

`__init__` does not return a value.

**Why:** Returning anything but `None` from `__init__` raises TypeError.

```snipe
match:
  kind: return_statement
  regex: '^return\s+\S'
  has: {nthChild: 1, pattern: $V}
  not: {regex: '^return\s+None$'}
  inside:
    kind: function_definition
    stopBy: {kind: function_definition}
    has: {field: name, regex: '^__init__$'}
message:
  what: "`__init__` returns `$V`"
  why: "Returning anything but `None` from `__init__` raises a TypeError when the class is instantiated, so the object can never be created"
  after_fix: "The statement becomes a bare `return` and the value is dropped; the value was never usable because returning it raised, but check it was not meant for another method"
fix: "return"
```

## Examples

### Python

#### Don't

```python
class A:
    def __init__(self, x):
        self.x = x
        return self
```

#### Do

```python
class A:
    def __init__(self, x):
        self.x = x
        return
```
