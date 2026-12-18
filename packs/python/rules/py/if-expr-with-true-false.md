---
id: py/if-expr-with-true-false
title: "bool(c), not True if c else False"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/SIM210, pylint/simplifiable-if-expression]
since: 0.5.0
---

`True if c else False` is written `bool(c)`.

**Why:** The conditional restates the truth value.

```snipe
match:
  pattern: True if $C else False
message:
  what: "`True if $C else False` converts `$C` to a boolean with a conditional"
  why: "The conditional restates the truth value of `$C`, so the reader must decode two literals to see `bool`"
  after_fix: "`bool($C)` replaces it with the same boolean result"
fix: "bool($C)"
```

## Examples

### Python

#### Don't

```python
flag = True if items else False
```

#### Do

```python
flag = bool(items)
```
