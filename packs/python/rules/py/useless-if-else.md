---
id: py/useless-if-else
title: "No conditional whose branches are equal"
languages: [python]
fix: suggest
fix_reason: "the condition is no longer evaluated, which matters if it has side effects"
stability: preview
ported_from: [ruff/RUF034]
since: 0.5.0
---

`a if cond else a` is written `a`.

**Why:** Both branches give the same value, so the condition decides nothing.

```snipe
match:
  pattern: $A if $C else $A
message:
  what: "`$A if $C else $A` gives `$A` on both sides"
  why: "Both branches have the same value, so the condition `$C` decides nothing and a reader wastes time looking for the difference"
  after_fix: "`$A` replaces the whole expression; the value is the same, but `$C` is no longer evaluated, which matters if it has side effects"
fix: "$A"
```

## Examples

### Python

#### Don't

```python
size = limit if big else limit
```

#### Do

```python
size = limit
```
