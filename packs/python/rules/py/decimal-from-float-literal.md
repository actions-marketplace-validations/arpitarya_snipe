---
id: py/decimal-from-float-literal
title: "Decimal from a string, not a float"
languages: [python]
fix: suggest
fix_reason: "the value changes: the string is the decimal the author wrote, the float is its binary approximation"
stability: preview
ported_from: [ruff/RUF032]
since: 0.5.0
---

`Decimal(0.1)` is written `Decimal("0.1")`.

**Why:** A float literal is converted through binary floating point first, so `Decimal(0.1)` is not one tenth.

```snipe
match:
  kind: call
  all:
    - has: {field: function, regex: '^(decimal\.)?Decimal$'}
    - has: {field: arguments, has: {kind: float, nthChild: 1, pattern: $F}, not: {has: {nthChild: 2}}}
message:
  what: "`Decimal($F)` is built from a float literal"
  why: "A float literal is converted through binary floating point first, so `Decimal(0.1)` is not one tenth but a long binary approximation of it"
  after_fix: "`Decimal(\"$F\")` is exactly the decimal you wrote; the value changes from the float's binary approximation to the exact one, which is almost always what was meant"
fix:
  - replace: {target: $F, with: '"$F"'}
```

## Examples

### Python

#### Don't

```python
price = Decimal(0.1)
```

#### Do

```python
price = Decimal("0.1")
```
