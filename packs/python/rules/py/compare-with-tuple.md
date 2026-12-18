---
id: py/compare-with-tuple
title: "x in (a, b), not x == a or x == b"
languages: [python]
fix: auto
fix_reason: "auto when the tested value is a plain name"
stability: preview
ported_from: [ruff/SIM109, pylint/consider-using-in]
since: 0.5.0
---

`x == a or x == b` is written `x in (a, b)`.

**Why:** One membership test reads as the list of accepted values.

```snipe
match:
  pattern: $X == $A or $X == $B
constraints:
  X: {kind: identifier}
message:
  what: "`$X` is compared with `$A` and `$B` in two separate `==` tests"
  why: "The same name is tested twice and joined by `or`, so the accepted values are scattered across the condition instead of listed in one place"
  after_fix: "`$X in ($A, $B)` lists the accepted values once and gives the same result, since `$X` is a plain name and is evaluated once either way"
fix: "$X in ($A, $B)"
```

## Examples

### Python

#### Don't

```python
if mode == "a" or mode == "b":
    pass
```

#### Do

```python
if mode in ("a", "b"):
    pass
```
