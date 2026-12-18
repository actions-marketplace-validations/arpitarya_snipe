---
id: py/redundant-log-base
title: "math.log2(x), not math.log(x, 2)"
languages: [python]
fix: suggest
fix_reason: "`log2` is more precise, so results can change in the last digits"
stability: preview
ported_from: [ruff/FURB163]
since: 0.5.0
---

`math.log(x, 2)` is written `math.log2(x)` (and base 10 `math.log10(x)`). The fix covers base 2.

**Why:** The dedicated function is exact for powers of the base.

```snipe
match:
  pattern: math.log($X, 2)
message:
  what: "`math.log($X, 2)` computes a base-2 logarithm with the general function"
  why: "`math.log2` is exact for powers of two, while `math.log(x, 2)` divides two natural logarithms and can come out off in the last digits"
  after_fix: "`math.log2($X)` gives the exact result; values can change in the last digits, so a test that pins an exact float may need updating"
fix: "math.log2($X)"
```

## Examples

### Python

#### Don't

```python
bits = math.log(n, 2)
```

#### Do

```python
bits = math.log2(n)
```
