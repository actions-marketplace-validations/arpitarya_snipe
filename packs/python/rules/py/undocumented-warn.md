---
id: py/undocumented-warn
title: "logging.WARNING, not logging.WARN"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/LOG009]
since: 0.5.0
---

`logging.WARN` is written `logging.WARNING`.

**Why:** `WARN` is an undocumented alias.

```snipe
match:
  kind: attribute
  regex: '^logging\.WARN$'
message:
  what: "`$$MATCH` uses the undocumented alias of `logging.WARNING`"
  why: "`logging.WARN` is not in the documented API, so it can be dropped without notice and tools and readers do not expect it"
  after_fix: "The name becomes `logging.WARNING`, the same level value 30, so behaviour does not change"
fix: "logging.WARNING"
```

## Examples

### Python

#### Don't

```python
logger.setLevel(logging.WARN)
```

#### Do

```python
logger.setLevel(logging.WARNING)
```
