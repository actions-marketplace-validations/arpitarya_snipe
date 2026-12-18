---
id: py/invalid-hash-returned
title: "__hash__ returns an int"
languages: [python]
fix: manual
fix_reason: "the value the method should compute is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/invalid-hash-returned]
since: 0.5.0
---

`__hash__` does not return a literal that is not an int: `return "x"` is reported. (Pylint infers any returned value; this rule reads literals.)

**Why:** Python calls `__hash__` for a builtin operation and raises `TypeError` when the value has the wrong type.

```snipe
match:
  kind: return_statement
  has: {nthChild: 1, pattern: $R, any: [{kind: string, not: {has: {kind: interpolation}}}, {kind: float}, {kind: none}, {kind: list}, {kind: tuple}, {kind: dictionary}]}
  inside:
    kind: function_definition
    stopBy: {any: [{kind: function_definition}, {kind: lambda}]}
    has: {field: name, regex: '^__hash__$'}
message:
  what: "`__hash__` is made to return the literal `$R`, which is not an `int`"
  why: "Python calls `__hash__` to use the object as a dict key or set member and raises `TypeError` when the value is not an int, so storing the object in either fails"
  after_fix: "Return an int from `__hash__`; what it is computed from is yours to decide, and the object can then be stored in sets and dicts"
```

## How to fix

1. Return an int from `__hash__`.

## Examples

### Python

#### Don't

```python
class A:
    def __hash__(self):
        return "x"
```

#### Do

```python
class A:
    def __hash__(self):
        return hash(self.n)
```
