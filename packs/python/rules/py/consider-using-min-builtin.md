---
id: py/consider-using-min-builtin
title: "x = min(x, y), not if x > y: x = y"
languages: [python]
fix: suggest
fix_reason: "on equal values `min` keeps the first argument"
stability: preview
ported_from: [pylint/consider-using-min-builtin]
since: 0.5.0
---

`if x > y: x = y` is written `x = min(x, y)`.

**Why:** `min` says what the branch computes.

```snipe
match:
  kind: if_statement
  pattern: |
    if $X > $Y:
        $X = $Y
  not: {has: {any: [{kind: else_clause}, {kind: elif_clause}]}}
message:
  what: "`if $X > $Y: $X = $Y` keeps the smaller of `$X` and `$Y`"
  why: "A four-line branch computes a minimum, and the reader has to work out the intent from the comparison and the assignment"
  after_fix: "`$X = min($X, $Y)` says it directly; on equal values `min` keeps the first argument, so a type where equal values differ, or NaN, may give another result"
fix: "$X = min($X, $Y)"
```

## Examples

### Python

#### Don't

```python
if low > value:
    low = value
```

#### Do

```python
low = min(low, value)
```
