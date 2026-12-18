---
id: py/swap-with-temporary-variable
title: "a, b = b, a, not a temporary"
languages: [python]
fix: suggest
fix_reason: "the temporary name is no longer bound afterwards"
stability: preview
ported_from: [ruff/PLR1712, pylint/consider-swap-variables]
since: 0.5.0
---

`t = a; a = b; b = t` is written `a, b = b, a`.

**Why:** Tuple assignment swaps in one statement.

```snipe
match:
  kind: expression_statement
  has: {kind: assignment, pattern: $T = $A}
  precedes:
    kind: expression_statement
    has: {kind: assignment, pattern: $A = $B}
    pattern: $S2
    precedes: {kind: expression_statement, has: {kind: assignment, pattern: $B = $T}, pattern: $S3}
constraints:
  T: {kind: identifier}
  A: {kind: identifier}
  B: {kind: identifier}
message:
  what: "`$A` and `$B` are swapped through the temporary `$T`"
  why: "Three statements do what one tuple assignment does, and the extra name `$T` is left behind in scope"
  after_fix: "`$A, $B = $B, $A` swaps them in one statement; `$T` is no longer bound afterwards, so any later use of it would now fail"
fix:
  - remove: $S2
  - remove: $S3
  - replace: "$A, $B = $B, $A"
```

## Examples

### Python

#### Don't

```python
tmp = x
x = y
y = tmp
```

#### Do

```python
x, y = y, x
```
