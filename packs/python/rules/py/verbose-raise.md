---
id: py/verbose-raise
title: "raise, not raise e"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/TRY201]
since: 0.5.0
---

In `except E as e:`, re-raising the caught exception is written `raise`, not `raise e`.

**Why:** A bare `raise` keeps the traceback exactly; `raise e` adds a line to it.

```snipe
match:
  kind: raise_statement
  pattern: raise $E
  inside:
    kind: except_clause
    stopBy: {kind: function_definition}
    has: {kind: as_pattern, has: {kind: as_pattern_target, has: {kind: identifier, pattern: $E}}}
constraints:
  E: {kind: identifier}
message:
  what: "`raise $E` re-raises the exception the handler caught"
  why: "A bare `raise` keeps the original traceback exactly, while `raise $E` adds an extra line pointing at the re-raise, which makes the trace harder to read"
  after_fix: "A bare `raise` replaces it and raises the same exception; only the traceback loses the extra line"
fix: "raise"
```

## Examples

### Python

#### Don't

```python
try:
    go()
except OSError as e:
    log(e)
    raise e
```

#### Do

```python
try:
    go()
except OSError as e:
    log(e)
    raise
```
