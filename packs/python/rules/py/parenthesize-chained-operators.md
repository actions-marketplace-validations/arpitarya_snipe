---
id: py/parenthesize-chained-operators
title: "Parenthesize `and` inside `or`"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/RUF021]
since: 0.5.0
---

An `and` expression that is an operand of `or` is parenthesized: `(a and b) or c`.

**Why:** `and` binds tighter than `or`, which few readers remember; the parentheses say which grouping is meant without changing it.

```snipe
match:
  kind: boolean_operator
  has: {field: operator, regex: '^and$'}
  inside: {kind: boolean_operator, has: {field: operator, regex: '^or$'}}
message:
  what: "`$$MATCH` mixes `and` inside `or` with no parentheses"
  why: "`and` binds tighter than `or`, which few readers remember, so the grouping is easy to misread and a later edit can change it by accident"
  after_fix: "Parentheses are added around the `and`; the grouping is the one Python already used, so the result is the same"
fix: "($$MATCH)"
```

## Examples

### Python

#### Don't

```python
ok = a and b or c
```

#### Do

```python
ok = (a and b) or c
```
