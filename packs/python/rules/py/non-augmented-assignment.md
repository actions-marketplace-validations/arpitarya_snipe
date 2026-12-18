---
id: py/non-augmented-assignment
title: "x += 1, not x = x + 1"
languages: [python]
fix: suggest
fix_reason: "`+=` mutates a mutable left operand in place, which other references see"
stability: preview
ported_from: [ruff/PLR6104, pylint/consider-using-augmented-assign]
since: 0.5.0
---

`x = x + y` (and `-`, `*`, `/`, `//`, `%`, `**`, `|`, `&`, `^`, `<<`, `>>`) is written `x += y`. The fix covers `+`.

**Why:** The augmented form names the target once.

```snipe
match:
  kind: assignment
  pattern: $X = $X + $Y
  not: {has: {field: type, kind: type}}
constraints:
  X: {any: [{kind: identifier}, {kind: attribute}]}
message:
  what: "`$X = $X + $Y` names the target `$X` twice"
  why: "The augmented form states the target once, so the two sides cannot drift apart through a typo, and for a mutable object `+=` can update it in place where `x = x + y` builds a new one"
  after_fix: "`$X += $Y` replaces it; for numbers and strings the result is the same, but for a list or similar mutable object `+=` changes it in place and every other reference to it sees the change"
fix: "$X += $Y"
```

## Examples

### Python

#### Don't

```python
count = count + 1
```

#### Do

```python
count += 1
```
