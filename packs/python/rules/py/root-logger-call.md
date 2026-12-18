---
id: py/root-logger-call
title: "No logging through the root logger"
languages: [python]
fix: manual
fix_reason: "a module logger, `logging.getLogger(__name__)`, is added and every call goes through it"
fix_exception: restructure
stability: preview
ported_from: [ruff/LOG015]
since: 0.5.0
---

A module logs through its own logger, not with `logging.info(...)`, `logging.warning(...)` and the other module-level functions.

**Why:** The root logger cannot be configured per module, and its calls hide which module logged.

```snipe
match:
  kind: call
  has: {field: function, pattern: $F, regex: '^logging\.(debug|info|warning|warn|error|critical|exception|log)$'}
message:
  what: "`$F(...)` logs through the root logger"
  why: "The root logger cannot be configured per module and its records do not show which module logged, so filtering or silencing one module's output is not possible"
  after_fix: "A module-level `logger = logging.getLogger(__name__)` is added and the call goes through it; the messages now carry the module name and can be configured per module, and handlers set up for the root logger still receive them"
```

## How to fix

1. Add `logger = logging.getLogger(__name__)` at module level and call `logger.info(...)` and the rest on it.

## Examples

### Python

#### Don't

```python
import logging
logging.info("started")
```

#### Do

```python
import logging
logger = logging.getLogger(__name__)
logger.info("started")
```
