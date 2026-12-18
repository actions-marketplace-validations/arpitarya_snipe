---
id: py/logging-string-format
title: "No str.format in a logging call"
languages: [python]
fix: manual
fix_reason: "turning `{}` fields into `%s` with arguments rewrites the format string"
fix_exception: restructure
stability: preview
ported_from: [ruff/G001, pylint/logging-format-interpolation]
since: 0.5.0
---

A logging call's message is not built with `"...".format(...)`.

**Why:** Logging formats lazily, only when the message is emitted; `.format` formats every time.

```snipe
match:
  kind: call
  has: {field: function, kind: attribute, regex: '\.format$', has: {field: object, kind: string}}
  inside: {kind: argument_list, inside: {kind: call, has: {field: function, pattern: $LOG, regex: '^(logging|logger|log|LOGGER|LOG|_logger|_log|self\.logger|self\.log)\.(debug|info|warning|warn|error|exception|critical|log)$'}}}
message:
  what: "The message passed to `$LOG` is built with `.format()`"
  why: "`.format` runs on every call even when the level drops the message, and the finished text replaces the template that log tools group records by"
  after_fix: "Write the message with `%s` placeholders and pass the values as arguments, as in `logger.info(\"user %s\", user)`; this rewrites the string by hand and makes the formatting lazy"
```

## How to fix

1. Write the message with `%s` placeholders and pass the values as arguments: `logger.info("user %s", user)`.

## Examples

### Python

#### Don't

```python
logger.info("user {}".format(user))
```

#### Do

```python
logger.info("user %s", user)
```
