---
id: py/while-one
title: "while True, not while 1"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP048]
since: 0.5.0
---

`while 1:` is written `while True:`.

**Why:** `True` says the loop runs until a `break`.

```snipe
match:
  kind: integer
  regex: '^1$'
  inside: {kind: while_statement, field: condition}
message:
  what: "`while 1:` uses the integer `1` as its always-true condition (line $$LINE)"
  why: "`True` states that the loop runs until a `break`, while `1` makes the reader decode a number as a boolean"
  after_fix: "`True` replaces `1`; the loop runs exactly as before, so behaviour does not change"
fix: "True"
```

## Examples

### Python

#### Don't

```python
while 1:
    step()
```

#### Do

```python
while True:
    step()
```
