---
id: py/needless-else
title: "No empty else"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/RUF047]
since: 0.5.0
---

An `else:` whose body is only `pass` or `...` is removed.

**Why:** It says nothing and makes the reader look for a missing branch.

```snipe
match:
  kind: else_clause
  has: {field: body, pattern: $B, regex: '^(pass|\.\.\.)$'}
  not: {inside: {kind: try_statement}}
message:
  what: "This `else` branch holds only `$B`"
  why: "An `else` that does nothing makes the reader look for a missing branch and adds a line with no effect"
  after_fix: "The empty `else` is removed; the program runs the same"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
if ready:
    go()
else:
    pass
```

#### Do

```python
if ready:
    go()
```
