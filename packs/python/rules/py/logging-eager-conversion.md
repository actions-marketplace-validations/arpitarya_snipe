---
id: py/logging-eager-conversion
title: "No str() on a logging argument"
languages: [python]
fix: suggest
fix_reason: "`%s` already calls `str`; it differs only if the format uses another conversion for that argument"
stability: preview
ported_from: [ruff/RUF065]
since: 0.5.0
---

An argument after a logging call's format string is not wrapped in `str()` when the format uses only `%s`.

**Why:** Logging formats lazily with `%s`; the call converts eagerly even when the message is not emitted.

```snipe
match:
  pattern: str($X)
  inside:
    kind: argument_list
    has: {kind: string, nthChild: 1, has: {kind: string_content, regex: '%s'}, not: {has: {kind: string_content, regex: '%[^s%]'}}}
    inside: {kind: call, has: {field: function, pattern: $LOG, regex: '^(logging|logger|log|LOGGER|LOG|_logger|_log|self\.logger|self\.log)\.(debug|info|warning|warn|error|exception|critical)$'}}
constraints:
  X: {not: {any: [{kind: keyword_argument}, {kind: list_splat}]}}
message:
  what: "`str($X)` is passed to `$LOG` for a `%s` placeholder"
  why: "`%s` already converts the argument, and logging does it only when the record is emitted, so the explicit `str()` does the work even when the level drops the message"
  after_fix: "`$X` is passed as it is and `%s` converts it lazily; the text is the same, unless the format uses another conversion for this argument"
fix: "$X"
```

## Examples

### Python

#### Don't

```python
logger.info("user %s", str(user))
```

#### Do

```python
logger.info("user %s", user)
```
