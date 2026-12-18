---
id: py/direct-logger-instantiation
title: "logging.getLogger, not logging.Logger()"
languages: [python]
fix: suggest
fix_reason: "the logger joins the logging hierarchy, so configured handlers now apply"
stability: preview
ported_from: [ruff/LOG001]
since: 0.5.0
---

Loggers are created with `logging.getLogger(name)`, not `logging.Logger(name)`.

**Why:** A directly built logger is outside the hierarchy and ignores configuration.

```snipe
match:
  pattern: logging.Logger($$$A)
message:
  what: "`$$MATCH` builds a logger directly"
  why: "A logger made with `logging.Logger(...)` is outside the logging hierarchy, so it ignores the configured handlers and levels and its records are lost or unformatted"
  after_fix: "`logging.getLogger(...)` joins the hierarchy, so configured handlers now apply; output that was silent before may start to appear"
fix: "logging.getLogger($$$A)"
```

## Examples

### Python

#### Don't

```python
log = logging.Logger(__name__)
```

#### Do

```python
log = logging.getLogger(__name__)
```
