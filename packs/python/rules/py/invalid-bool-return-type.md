---
id: py/invalid-bool-return-type
title: "__bool__ returns a bool"
languages: [python]
fix: manual
fix_reason: "the right truth value is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PLE0304]
since: 0.5.0
---

`__bool__` does not return a literal that is not `True` or `False`.

**Why:** `bool()` raises TypeError on anything else.

```snipe
match:
  kind: return_statement
  has: {pattern: $R, any: [{kind: integer}, {kind: float}, {kind: string}, {kind: none}, {kind: list}, {kind: tuple}, {kind: dictionary}]}
  inside: {kind: function_definition, stopBy: {kind: function_definition}, has: {field: name, regex: '^__bool__$'}}
message:
  what: "`__bool__` returns `$R`, which is not `True` or `False`"
  why: "`bool(obj)` and every `if obj:` call `__bool__` and raise `TypeError` when the result is not a bool, so any truth test on this object crashes"
  after_fix: "Return `True` or `False`, or wrap the value in `bool(...)`; which truth value the object should have is yours to decide, and truth tests then work"
```

## How to fix

1. Return `True` or `False` (or `bool(...)`).

## Examples

### Python

#### Don't

```python
class A:
    def __bool__(self):
        return 1
```

#### Do

```python
class A:
    def __bool__(self):
        return True
```
