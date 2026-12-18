---
id: py/named-expr-without-context
title: "No walrus as a statement"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PLW0131]
since: 0.5.0
---

A bare `(x := value)` statement is written `x = value`.

**Why:** The walrus exists to bind inside an expression; as a statement it is just an assignment.

```snipe
match:
  kind: expression_statement
  has: {kind: parenthesized_expression, has: {kind: named_expression, pattern: $N := $V}}
message:
  what: "`($N := $V)` is a walrus used as a whole statement"
  why: "The walrus exists to bind a name inside a larger expression; as a statement it is only an assignment written in an unusual way"
  after_fix: "`$N = $V` binds the same name to the same value; behaviour does not change"
fix: "$N = $V"
```

## Examples

### Python

#### Don't

```python
(count := 0)
```

#### Do

```python
count = 0
```
