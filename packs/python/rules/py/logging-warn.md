---
id: py/logging-warn
title: "logging.warning, not warn"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/G010]
since: 0.5.0
---

`logger.warn()` is written `logger.warning()`.

**Why:** `warn` is a deprecated alias, removed in Python 3.13.

```snipe
match:
  kind: attribute
  pattern: $L.warn
  inside: {kind: call, field: function}
constraints:
  L: {regex: '^(logging|logger|log|LOGGER|LOG|_logger|_log|self\.logger|self\.log)$'}
message:
  what: "`$L.warn` calls the deprecated alias of `warning`"
  why: "`Logger.warn` has been deprecated since Python 3.3 and was removed in Python 3.13, so this call raises an AttributeError on a current interpreter"
  after_fix: "`$L.warning` is the same call under its real name; the logged record and its level are unchanged"
fix: "$L.warning"
```

## Examples

### Python

#### Don't

```python
logger.warn("disk low")
```

#### Do

```python
logger.warning("disk low")
```
