---
id: py/if-expr-min-max
title: "min()/max(), not a conditional"
languages: [python]
fix: suggest
fix_reason: "on equal values `min`/`max` return the first argument, where the conditional may return the second"
stability: preview
ported_from: [ruff/FURB136]
since: 0.5.0
---

`a if a > b else b` is written `max(a, b)`. (The `min` forms are left out.)

**Why:** `max` names the comparison.

```snipe
match:
  pattern: $A if $A > $B else $B
message:
  what: "`$A if $A > $B else $B` picks the larger of `$A` and `$B` by hand"
  why: "The conditional spells out a comparison that `max` names, and repeats both operands"
  after_fix: "`max($A, $B)` replaces it; on equal values `max` returns the first argument where the conditional may return the second, which matters only if they differ in identity or type"
fix: "max($A, $B)"
```

## Examples

### Python

#### Don't

```python
top = x if x > y else y
```

#### Do

```python
top = max(x, y)
```
