---
id: py/misplaced-bare-raise
title: "No bare raise outside an except block"
languages: [python]
fix: manual
fix_reason: "which exception to raise is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/PLE0704]
since: 0.5.0
---

A bare `raise` appears only inside an `except` block (or a function called from one).

**Why:** Elsewhere there is no exception to re-raise, and it raises RuntimeError.

```snipe
match:
  kind: raise_statement
  regex: '^raise$'
  not: {inside: {stopBy: end, any: [{kind: except_clause}, {kind: function_definition}]}}
message:
  what: "A bare `raise` appears outside any `except` block (line $$LINE)"
  why: "A bare `raise` re-raises the exception being handled; with none active it raises RuntimeError instead of the error the author meant"
  after_fix: "You decide which exception belongs here and raise it with a message, for example `raise ValueError(...)`; the code then fails with that error and not a RuntimeError"
```

## How to fix

1. Raise a specific exception: `raise ValueError(...)`.

## Examples

### Python

#### Don't

```python
if bad:
    raise
```

#### Do

```python
if bad:
    raise ValueError("bad input")
```
