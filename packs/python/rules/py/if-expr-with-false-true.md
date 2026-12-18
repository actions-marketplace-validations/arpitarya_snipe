---
id: py/if-expr-with-false-true
title: "not c, not False if c else True"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/SIM211]
since: 0.5.0
---

`False if c else True` is written `not c`.

**Why:** The conditional restates the negation.

```snipe
match:
  pattern: False if $C else True
message:
  what: "`False if $C else True` negates `$C` with a conditional"
  why: "The conditional restates the negation, so the reader must decode two literals to see `not`"
  after_fix: "`not $C` replaces it with the same boolean result"
fix: "not $C"
```

## Examples

### Python

#### Don't

```python
empty = False if items else True
```

#### Do

```python
empty = not items
```
