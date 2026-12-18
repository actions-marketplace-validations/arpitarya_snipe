---
id: py/reimplemented-builtin
title: "any(), not a loop that returns True"
languages: [python]
fix: suggest
fix_reason: "the loop and the return after it become one `return any(...)`"
stability: preview
ported_from: [ruff/SIM110, pylint/consider-using-any-or-all]
since: 0.5.0
---

`for x in xs: if cond: return True` followed by `return False` is written `return any(cond for x in xs)`.

**Why:** `any` says what the loop computes.

```snipe
match:
  kind: for_statement
  pattern: |
    for $X in $XS:
        if $C:
            return True
  precedes: {kind: return_statement, regex: '^return\s+False$', pattern: $RET}
message:
  what: "This loop returns `True` when `$C` holds for any `$X` in `$XS`"
  why: "`any` states what the loop computes, where the loop and the `return False` after it make the reader work it out"
  after_fix: "`return any($C for $X in $XS)` replaces the loop and the `return False`; it returns the same result and still stops at the first match"
fix:
  - remove: $RET
  - replace: "return any($C for $X in $XS)"
```

## Examples

### Python

#### Don't

```python
def has_neg(xs):
    for x in xs:
        if x < 0:
            return True
    return False
```

#### Do

```python
def has_neg(xs):
    return any(x < 0 for x in xs)
```
