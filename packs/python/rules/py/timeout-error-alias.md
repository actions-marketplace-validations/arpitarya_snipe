---
id: py/timeout-error-alias
title: "TimeoutError, not asyncio.TimeoutError"
languages: [python]
fix: suggest
fix_reason: "the alias is the builtin only from Python 3.11"
stability: preview
ported_from: [ruff/UP041]
since: 0.5.0
---

`asyncio.TimeoutError` and `socket.timeout` are written `TimeoutError` (Python 3.11+).

**Why:** They are aliases of the builtin.

```snipe
match:
  kind: attribute
  regex: '^(asyncio\.TimeoutError|socket\.timeout)$'
  not: {inside: {kind: attribute}}
message:
  what: "`$$MATCH` is an alias of the builtin `TimeoutError`"
  why: "The module-level name only points at the builtin, so two names for one exception make the code harder to read and to search"
  after_fix: "The name becomes `TimeoutError` (Python 3.11+); before 3.11 the alias was a different class, so on older Python an `except` of the builtin would no longer catch it"
fix: "TimeoutError"
```

## Examples

### Python

#### Don't

```python
try:
    await job
except asyncio.TimeoutError:
    pass
```

#### Do

```python
try:
    await job
except TimeoutError:
    pass
```
