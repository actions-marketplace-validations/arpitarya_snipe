---
id: py/unnecessary-range-start
title: "range(n), not range(0, n)"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PIE808]
since: 0.5.0
---

`range(0, n)` is written `range(n)`.

**Why:** 0 is the default start.

```snipe
match:
  pattern: range(0, $N)
constraints:
  N: {not: {any: [{kind: keyword_argument}, {kind: list_splat}]}}
message:
  what: "`range(0, $N)` spells out the default start"
  why: "0 is the default start of `range`, so writing it adds an argument a reader must check against the default"
  after_fix: "It becomes `range($N)`, which yields the same numbers"
fix: "range($N)"
```

## Examples

### Python

#### Don't

```python
for i in range(0, 10):
    pass
```

#### Do

```python
for i in range(10):
    pass
```
