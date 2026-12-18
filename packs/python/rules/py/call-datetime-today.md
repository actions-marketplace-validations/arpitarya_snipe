---
id: py/call-datetime-today
title: "No datetime.today()"
languages: [python]
fix: suggest
fix_reason: "UTC is suggested; review that the code meant UTC, and that comparisons with naive datetimes are updated"
stability: preview
ported_from: [ruff/DTZ002]
since: 0.5.0
---

`datetime.datetime.today()` is replaced by `datetime.datetime.now(tz=...)`.

**Why:** `today()` returns a naive local time.

```snipe
match:
  kind: call
  has: {field: function, regex: '^datetime\.datetime\.today$'}
message:
  what: "`$$MATCH` returns a naive local time"
  why: "`today()` has no time zone, so the result depends on the machine and cannot be compared safely with aware datetimes"
  after_fix: "`datetime.datetime.now(tz=datetime.timezone.utc)` is timezone-aware in UTC; check that UTC was meant, and update comparisons with naive datetimes, which now raise"
fix: 'datetime.datetime.now(tz=datetime.timezone.utc)'
```

## Examples

### Python

#### Don't

```python
now = datetime.datetime.today()
```

#### Do

```python
now = datetime.datetime.now(tz=datetime.timezone.utc)
```
