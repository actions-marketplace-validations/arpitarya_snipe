---
id: py/invalid-format-returned
title: "__format__ returns a str"
languages: [python]
fix: manual
fix_reason: "the value the method should compute is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/invalid-format-returned]
since: 0.5.0
---

`__format__` does not return a literal that is not a str: `return 1` is reported. (Pylint infers any returned value; this rule reads literals.)

**Why:** Python calls `__format__` for a builtin operation and raises `TypeError` when the value has the wrong type.

```snipe
match:
  kind: return_statement
  has: {nthChild: 1, pattern: $R, any: [{kind: integer}, {kind: float}, {kind: 'true'}, {kind: 'false'}, {kind: none}, {kind: list}, {kind: dictionary}, {kind: tuple}, {kind: set}]}
  inside:
    kind: function_definition
    stopBy: {any: [{kind: function_definition}, {kind: lambda}]}
    has: {field: name, regex: '^__format__$'}
message:
  what: "`__format__` is made to return the literal `$R`, which is not a `str`"
  why: "`format(obj)` and f-strings call `__format__` and raise `TypeError` when the result is not a string, so formatting the object crashes"
  after_fix: "Return a `str` from `__format__`; the text is yours to decide, and formatting then works"
```

## How to fix

1. Return a str from `__format__`.

## Examples

### Python

#### Don't

```python
class A:
    def __format__(self):
        return 1
```

#### Do

```python
class A:
    def __format__(self):
        return format(self.n, spec)
```
