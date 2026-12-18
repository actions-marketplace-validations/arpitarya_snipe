---
id: py/f-string-percent-format
title: "No % formatting of an f-string"
languages: [python]
fix: manual
fix_reason: "which values belong in the string is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/RUF073]
since: 0.5.0
---

An f-string is not the left operand of `%`.

**Why:** The f-string is already formatted; `%` then formats the result again, usually by mistake (and fails on a literal `%`).

```snipe
match:
  kind: binary_operator
  has: {field: operator, regex: '^%$'}
  all:
    - has: {field: left, kind: string, regex: '^[rRbB]?[fF]'}
message:
  what: "An f-string is the left operand of `%` (line $$LINE)"
  why: "The f-string is already formatted when `%` runs, so the result is formatted a second time; this is usually a mistake and raises on any literal `%` in the text"
  after_fix: "You move the `%` operands into the f-string's `{}` fields and drop `%`; the message is built once, and the result differs from today's if `%` was producing the output"
```

## How to fix

1. Move the `%` operands into the f-string's `{}` fields and drop `%`.

## Examples

### Python

#### Don't

```python
msg = f"{user}: %s" % reason
```

#### Do

```python
msg = f"{user}: {reason}"
```
