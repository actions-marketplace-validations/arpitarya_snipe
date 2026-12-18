---
id: py/invalid-getnewargs-returned
title: "__getnewargs__ returns a tuple"
languages: [python]
fix: manual
fix_reason: "the value the method should compute is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/invalid-getnewargs-returned]
since: 0.5.0
---

`__getnewargs__` does not return a literal that is not a tuple: `return [1]` is reported. (Pylint infers any returned value; this rule reads literals.)

**Why:** Python calls `__getnewargs__` for a builtin operation and raises `TypeError` when the value has the wrong type.

```snipe
match:
  kind: return_statement
  has: {nthChild: 1, pattern: $R, any: [{kind: string, not: {has: {kind: interpolation}}}, {kind: integer}, {kind: float}, {kind: none}, {kind: list}, {kind: dictionary}]}
  inside:
    kind: function_definition
    stopBy: {any: [{kind: function_definition}, {kind: lambda}]}
    has: {field: name, regex: '^__getnewargs__$'}
message:
  what: "`__getnewargs__` is made to return the literal `$R`, which is not a tuple"
  why: "`pickle` and `copy` call `__getnewargs__` and raise `TypeError` unless it returns a tuple, so the object cannot be pickled or copied"
  after_fix: "Return a tuple of the arguments `__new__` needs; what it holds is yours to decide, and pickling then works"
```

## How to fix

1. Return a tuple from `__getnewargs__`.

## Examples

### Python

#### Don't

```python
class A:
    def __getnewargs__(self):
        return [1]
```

#### Do

```python
class A:
    def __getnewargs__(self):
        return (1,)
```
