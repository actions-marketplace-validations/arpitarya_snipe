---
id: py/invalid-bytes-returned
title: "__bytes__ returns bytes"
languages: [python]
fix: manual
fix_reason: "the value the method should compute is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/invalid-bytes-returned]
since: 0.5.0
---

`__bytes__` does not return a literal that is not bytes: `return "data"` is reported. (Pylint infers any returned value; this rule reads literals.)

**Why:** Python calls `__bytes__` for a builtin operation and raises `TypeError` when the value has the wrong type.

```snipe
match:
  kind: return_statement
  has: {nthChild: 1, pattern: $R, any: [{kind: integer}, {kind: float}, {kind: 'true'}, {kind: 'false'}, {kind: none}, {kind: list}, {kind: dictionary}, {kind: tuple}, {kind: string, not: {regex: '^[bB]'}}]}
  inside:
    kind: function_definition
    stopBy: {any: [{kind: function_definition}, {kind: lambda}]}
    has: {field: name, regex: '^__bytes__$'}
message:
  what: "`__bytes__` is made to return the literal `$R`, which is not `bytes`"
  why: "Python calls `__bytes__` for `bytes(obj)` and raises `TypeError` when the value has the wrong type, so the conversion fails at run time"
  after_fix: "Return a `bytes` value from `__bytes__`; the content is yours to decide, and `bytes(obj)` then succeeds"
```

## How to fix

1. Return bytes from `__bytes__`.

## Examples

### Python

#### Don't

```python
class A:
    def __bytes__(self):
        return "data"
```

#### Do

```python
class A:
    def __bytes__(self):
        return b"data"
```
