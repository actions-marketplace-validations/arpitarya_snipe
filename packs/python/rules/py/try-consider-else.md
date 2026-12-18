---
id: py/try-consider-else
title: "A return after the guarded work goes in else"
languages: [python]
fix: manual
fix_reason: "the statements move from the `try` into an `else` block"
fix_exception: restructure
stability: preview
ported_from: [ruff/TRY300]
since: 0.5.0
---

A `try` whose body ends in `return`, after other statements, and that has an `except` handler and no `else`, moves the `return` into an `else` block.

**Why:** Only the statements that can raise belong in the `try`; the `return` in it widens what the handler catches.

```snipe
match:
  kind: return_statement
  nthChild: {position: 1, reverse: true}
  inside:
    kind: block
    has: {nthChild: 2, not: {kind: comment}}
    inside:
      kind: try_statement
      field: body
      inside: {kind: function_definition, stopBy: end, has: {field: name, pattern: $F}}
      has: {kind: except_clause}
      not: {has: {kind: else_clause}}
message:
  what: "The `return` ends the `try` body in `$F`, after other statements"
  why: "Only the statements that can raise belong in the `try`; the `return` inside it widens what the handler catches, so an error raised by it is handled as if it came from the guarded work"
  after_fix: "You add an `else:` after the handlers and move the `return` (and any statements after the last one that can raise) into it; the handler then covers only the guarded work, and the returned value is unchanged"
```

## How to fix

1. Add an `else:` after the handlers and move the `return` (and the statements after the last one that can raise) into it.

## Examples

### Python

#### Don't

```python
def load(p):
    try:
        data = read(p)
        return parse(data)
    except OSError:
        return None
```

#### Do

```python
def load(p):
    try:
        data = read(p)
    except OSError:
        return None
    else:
        return parse(data)
```
