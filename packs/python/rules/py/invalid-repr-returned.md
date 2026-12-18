---
id: py/invalid-repr-returned
title: "__repr__ returns a str"
languages: [python]
fix: manual
fix_reason: "the value the method should compute is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/invalid-repr-returned]
since: 0.5.0
---

`__repr__` does not return a literal that is not a str: `return 1` is reported. (Pylint infers any returned value; this rule reads literals.)

**Why:** Python calls `__repr__` for a builtin operation and raises `TypeError` when the value has the wrong type.

```snipe
match:
  kind: return_statement
  has: {nthChild: 1, pattern: $R, any: [{kind: integer}, {kind: float}, {kind: 'true'}, {kind: 'false'}, {kind: none}, {kind: list}, {kind: dictionary}, {kind: tuple}, {kind: set}]}
  inside:
    kind: function_definition
    stopBy: {any: [{kind: function_definition}, {kind: lambda}]}
    has: {field: name, regex: '^__repr__$'}
message:
  what: "`__repr__` is made to return the literal `$R`, which is not a `str`"
  why: "`repr(obj)`, the debugger, tracebacks and `%r` logging call `__repr__` and raise `TypeError` when the value is not a string, so printing the object for debugging fails"
  after_fix: "Return a `str` from `__repr__`; the text is yours to decide, and the object can then be printed and logged"
```

## How to fix

1. Return a str from `__repr__`.

## Examples

### Python

#### Don't

```python
class A:
    def __repr__(self):
        return 1
```

#### Do

```python
class A:
    def __repr__(self):
        return f"A({self.n})"
```
