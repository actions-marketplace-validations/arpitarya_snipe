---
id: py/trailing-comma-on-bare-tuple
title: "No accidental one-element tuple"
languages: [python]
fix: manual
fix_reason: "whether a tuple was meant is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/COM818]
since: 0.5.0
---

An assignment or return value is not a single item followed by a comma (`x = 1,`).

**Why:** The trailing comma makes a tuple, which is rarely meant and easy to miss.

```snipe
match:
  kind: expression_list
  regex: ',\s*$'
  not: {has: {nthChild: 2}}
  has: {nthChild: 1, pattern: $V}
  inside: {any: [{kind: assignment}, {kind: return_statement}]}
message:
  what: "`$V,` makes a one-element tuple of `$V`"
  why: "The trailing comma turns the value into a tuple where a single value is expected, so later code that uses it as a plain value fails or misbehaves, and the comma is easy to miss"
  after_fix: "You remove the comma, or write `($V,)` if a tuple is meant; the value is then the plain item or an explicit tuple"
```

## How to fix

1. Remove the comma, or write the tuple in parentheses `(x,)` if it is meant.

## Examples

### Python

#### Don't

```python
timeout = 30,
```

#### Do

```python
timeout = 30
```
