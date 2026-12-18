---
id: py/binary-op-exception
title: "except (A, B), not except A or B"
languages: [python]
fix: suggest
fix_reason: "the handler then also catches `B`, which `A or B` never did"
stability: preview
ported_from: [ruff/PLW0711]
since: 0.5.0
---

Several exception types are caught with a tuple, not with `or` or `and`.

**Why:** `A or B` evaluates to `A`, so `B` is never caught.

```snipe
match:
  kind: boolean_operator
  pattern: $A or $B
  inside: {kind: except_clause}
message:
  what: "`except $A or $B` evaluates to `$A` alone"
  why: "`$A or $B` is a boolean expression that returns `$A` (a class is always true), so `$B` is never caught and its errors escape the handler"
  after_fix: "The clause becomes `except ($A, $B)`; the handler now also catches `$B`, which the old code never did, so errors that used to propagate will be handled"
fix: "($A, $B)"
```

## Examples

### Python

#### Don't

```python
try:
    go()
except ValueError or TypeError:
    pass
```

#### Do

```python
try:
    go()
except (ValueError, TypeError):
    pass
```
