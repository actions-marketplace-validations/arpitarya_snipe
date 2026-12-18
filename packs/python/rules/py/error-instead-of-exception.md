---
id: py/error-instead-of-exception
title: "logger.exception in an except block"
languages: [python]
fix: suggest
fix_reason: "the log record gains the traceback"
stability: preview
ported_from: [ruff/TRY400]
since: 0.5.0
---

Inside an `except` block, `logger.error(...)` is written `logger.exception(...)`.

**Why:** `exception` attaches the traceback the handler is about.

```snipe
match:
  kind: attribute
  pattern: $L.error
  inside:
    kind: call
    field: function
    not: {has: {field: arguments, has: {kind: keyword_argument, has: {field: name, regex: '^exc_info$'}}}}
    inside: {kind: except_clause, stopBy: {kind: function_definition}}
constraints:
  L: {regex: '^(logging|logger|log|LOGGER|LOG|_logger|_log|self\.logger|self\.log)$'}
message:
  what: "`$L.error` is called inside an `except` block"
  why: "`error` logs only the message, so the traceback of the exception being handled is lost and the failure is hard to trace"
  after_fix: "`$L.exception` logs at the same level and adds the traceback; the log record gains the traceback and nothing else changes"
fix: "$L.exception"
```

## Examples

### Python

#### Don't

```python
try:
    go()
except OSError:
    logger.error("failed")
```

#### Do

```python
try:
    go()
except OSError:
    logger.exception("failed")
```
