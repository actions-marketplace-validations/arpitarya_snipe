---
id: py/duplicate-class-field-definition
title: "No class attribute assigned twice"
languages: [python]
fix: suggest
fix_reason: "the earlier assignment is removed; review a use between the two"
stability: preview
ported_from: [ruff/PIE794]
since: 0.5.0
---

A name is assigned once in a class body.

**Why:** The later assignment wins; the earlier one is dead and usually a copy-paste slip.

```snipe
match:
  kind: expression_statement
  has: {kind: assignment, has: {field: left, kind: identifier, pattern: $N}}
  precedes: {stopBy: end, kind: expression_statement, has: {kind: assignment, has: {field: left, kind: identifier, pattern: $N}}}
  inside: {kind: block, inside: {kind: class_definition}}
message:
  what: "`$N` is assigned again later in the class body"
  why: "The later assignment wins, so this earlier value is dead; it is usually a copy-paste slip where another name was meant"
  after_fix: "The earlier assignment is removed and the class keeps the later value; check nothing between the two reads `$N`, because it saw this value"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
class Config:
    debug = False
    port = 80
    debug = True
```

#### Do

```python
class Config:
    port = 80
    debug = True
```
