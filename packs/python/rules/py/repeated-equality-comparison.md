---
id: py/repeated-equality-comparison
title: "x in (a, b), not x == a or x == b"
languages: [python]
fix: auto
fix_reason: "auto when the tested value is a plain name"
stability: preview
ported_from: [ruff/PLR1714]
since: 0.5.0
---

`x == a or x == b or x == c` is written `x in (a, b, c)`. The fix covers three alternatives (`py/compare-with-tuple` covers two).

**Why:** One membership test lists the accepted values.

```snipe
match:
  pattern: $X == $A or $X == $B or $X == $C
constraints:
  X: {kind: identifier}
message:
  what: "`$X` is compared with `==` to `$A`, `$B` and `$C` one by one"
  why: "One membership test lists the accepted values in one place, where three comparisons repeat `$X` and let one be mistyped for another name unnoticed"
  after_fix: "`$X in ($A, $B, $C)` gives the same result and evaluates `$X` once"
fix: "$X in ($A, $B, $C)"
```

## Examples

### Python

#### Don't

```python
if c == "a" or c == "b" or c == "c":
    pass
```

#### Do

```python
if c in ("a", "b", "c"):
    pass
```
