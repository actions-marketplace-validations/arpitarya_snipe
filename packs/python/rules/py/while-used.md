---
id: py/while-used
title: "No while loop"
languages: [python]
fix: manual
fix_reason: "the loop is rewritten over what it iterates"
fix_exception: restructure
stability: preview
ported_from: [pylint/while-used]
since: 0.5.0
---

Code iterates with `for`, not `while` (Pylint's opt-in `while_used` extension).

**Why:** A `for` loop states what it iterates and cannot forget to advance.

```snipe
match:
  kind: while_statement
message:
  what: "This `while` loop could iterate with `for` (line $$LINE)"
  why: "A `for` loop states what it iterates over and cannot forget to advance, while a `while` loop with a hand-kept counter can run forever or skip an item"
  after_fix: "You rewrite the loop as a `for` over a range, a sequence or an iterator; the loop then ends by itself, but a condition that is not a plain iteration needs its own care"
```

## How to fix

1. Rewrite the loop as a `for` over a range, a sequence or an iterator.

## Examples

### Python

#### Don't

```python
i = 0
while i < n:
    i += 1
```

#### Do

```python
for i in range(n):
    pass
```
