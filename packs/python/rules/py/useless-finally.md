---
id: py/useless-finally
title: "No empty finally"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/RUF072]
since: 0.5.0
---

A `finally:` whose body is only `pass` is removed (when the `try` keeps an `except`).

**Why:** It runs nothing.

```snipe
match:
  kind: finally_clause
  regex: '^finally\s*:\s*(pass|\.\.\.)\s*$'
  inside: {kind: try_statement, has: {kind: except_clause}}
message:
  what: "This `finally:` block holds only `pass` or `...` (line $$LINE)"
  why: "A `finally` whose body does nothing runs nothing, so it is clutter that suggests clean-up code that is not there"
  after_fix: "The `finally` clause is removed and the `try` keeps its `except`; behaviour is the same because the block did nothing"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
try:
    go()
except OSError:
    log()
finally:
    pass
```

#### Do

```python
try:
    go()
except OSError:
    log()
```
