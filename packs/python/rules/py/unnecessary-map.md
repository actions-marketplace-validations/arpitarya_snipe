---
id: py/unnecessary-map
title: "A generator, not map(lambda ...)"
languages: [python]
fix: suggest
fix_reason: "the generator evaluates lazily like `map`; review a lambda that captured a loop variable"
stability: preview
ported_from: [ruff/C417]
since: 0.5.0
---

`map(lambda x: expr, y)` is written `(expr for x in y)`.

**Why:** The generator says the same without a function call per item.

```snipe
match:
  pattern: "map(lambda $X: $E, $Y)"
constraints:
  X: {regex: '^\w+$'}
message:
  what: "`map(lambda $X: ...)` over `$Y` calls a function for each item"
  why: "The lambda adds a function call per item that a generator expression avoids, and the `map` form reads less directly"
  after_fix: "It becomes `($E for $X in $Y)`, a generator that is lazy like `map`; check a lambda that captured a loop variable, since it now reads the variable when the item is produced"
fix: "($E for $X in $Y)"
```

## Examples

### Python

#### Don't

```python
doubled = map(lambda n: n * 2, nums)
```

#### Do

```python
doubled = (n * 2 for n in nums)
```
