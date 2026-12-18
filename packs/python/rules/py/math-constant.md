---
id: py/math-constant
title: "math.pi, not 3.14159"
languages: [python]
fix: suggest
fix_reason: "the constant is more precise than the literal, so results can change in the last digits"
stability: preview
ported_from: [ruff/FURB152]
since: 0.5.0
---

A literal that approximates π, τ or e to at least two decimals (`3.14`, `6.28`, `2.71`) is written `math.pi`, `math.tau` or `math.e`. The fix covers π.

**Why:** The constant is exact to double precision and says what the number is.

```snipe
match:
  kind: float
  regex: '^3\.14\d*$'
message:
  what: "`$$MATCH` approximates pi by hand"
  why: "A typed-in value carries only a few digits and does not say what it is, so results differ from `math.pi` in the later digits and readers must guess the intent"
  after_fix: "`math.pi` is exact to double precision, so results can change in the last digits; `math` must be imported, and the code needs it as a name in scope"
fix: "math.pi"
```

## Examples

### Python

#### Don't

```python
area = 3.14159 * r * r
```

#### Do

```python
area = math.pi * r * r
```
