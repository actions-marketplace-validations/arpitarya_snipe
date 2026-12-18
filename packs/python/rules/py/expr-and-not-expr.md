---
id: py/expr-and-not-expr
title: "No x and not x"
languages: [python]
fix: auto
fix_reason: "auto when the operand is a plain name, which has no side effect"
stability: preview
ported_from: [ruff/SIM220]
since: 0.5.0
---

`x and not x` is always falsy and is written `False`.

**Why:** It can never be true; a different operand was probably meant.

```snipe
match:
  pattern: $X and not $X
  inside: {any: [{kind: if_statement}, {kind: elif_clause}, {kind: while_statement}]}
constraints:
  X: {kind: identifier}
message:
  what: "`$X and not $X` can never be true"
  why: "A value cannot be both truthy and falsy, so the condition is always false and its branch is dead; a different operand was probably meant"
  after_fix: "The condition becomes `False`, the value it always had; `$X` is a plain name with no side effect, so nothing is lost"
fix: "False"
```

## Examples

### Python

#### Don't

```python
if ready and not ready:
    go()
```

#### Do

```python
if False:
    go()
```
