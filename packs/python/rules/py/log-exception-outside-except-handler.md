---
id: py/log-exception-outside-except-handler
title: "logger.exception only in an except block"
languages: [python]
fix: suggest
fix_reason: "outside a handler there is no traceback to log, so `error` logs the same"
stability: preview
ported_from: [ruff/LOG004]
since: 0.5.0
---

Outside an `except` block, `logger.exception(...)` is written `logger.error(...)`.

**Why:** There is no exception to attach; `exception` logs `NoneType: None`.

```snipe
match:
  kind: attribute
  pattern: $L.exception
  inside: {kind: call, field: function, not: {inside: {kind: except_clause, stopBy: end}}}
  not: {inside: {kind: function_definition, stopBy: end}}
constraints:
  L: {regex: '^(logging|logger|log|LOGGER|LOG|_logger|_log)$'}
message:
  what: "`$L.exception` is called outside any `except` block"
  why: "`exception` attaches the exception being handled, and there is none here, so the log shows a useless `NoneType: None` traceback line"
  after_fix: "`$L.error` replaces `$L.exception`; it logs the same message at the same level without the empty traceback"
fix: "$L.error"
```

## Examples

### Python

#### Don't

```python
logger.exception("startup failed")
```

#### Do

```python
logger.error("startup failed")
```
