---
id: py/yoda-conditions
title: "The variable goes first in a comparison"
languages: [python]
fix: suggest
fix_reason: "swapping the operands calls the other side's `__eq__` first"
stability: preview
ported_from: [ruff/SIM300, pylint/misplaced-comparison-constant]
since: 0.5.0
---

`"a" == x` is written `x == "a"` (for `==`; Ruff also flips `!=`, `<` and `>`, which are left out).

**Why:** Code reads as the thing being tested, then the value it is tested against.

```snipe
match:
  kind: comparison_operator
  pattern: $L == $R
constraints:
  L: {not: {regex: '^[rRbB]?[fF]'}, any: [{kind: string}, {kind: integer}, {kind: float}, {kind: none}, {kind: 'true'}, {kind: 'false'}]}
  R: {any: [{kind: identifier}, {kind: attribute}, {kind: call}, {kind: subscript}]}
message:
  what: "`$L == $R` puts the constant `$L` before the tested value `$R`"
  why: "Code reads best as the thing tested, then the value it is tested against; the reversed order makes the reader pause to see which side is the variable"
  after_fix: "`$R == $L` replaces it; the result is the same for ordinary types, but the other side's `__eq__` is now called first, which can differ for a custom class"
fix: "$R == $L"
```

## Examples

### Python

#### Don't

```python
if "admin" == role:
    pass
```

#### Do

```python
if role == "admin":
    pass
```
