---
id: py/native-literals
title: "Literals, not str() or int() of a literal"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP018]
since: 0.5.0
---

`str("x")`, `int(1)`, `float(1.0)`, `bool(True)` and `bytes(b"x")` are written as the literal; `str()` as `""`.

**Why:** The call converts a value to the type it already has.

```snipe
match:
  any:
    - pattern: str($L)
    - pattern: int($L)
    - pattern: float($L)
  has: {field: function, pattern: $F}
constraints:
  L: {any: [{kind: string, not: {regex: '^[rR]?[bBfF]'}}, {kind: integer}, {kind: float}]}
message:
  what: "`$F($L)` converts a literal to the type it already has"
  why: "The literal is already of that type, so the call does nothing but add noise and hide that the value is a constant"
  after_fix: "The bare literal `$L` replaces the call; the value and its type are the same"
fix: "$L"
```

## Examples

### Python

#### Don't

```python
name = str("bob")
```

#### Do

```python
name = "bob"
```
