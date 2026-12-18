---
id: py/call-datetime-now-without-tzinfo
title: "datetime.now() with a time zone"
languages: [python]
fix: suggest
fix_reason: "UTC is suggested; review that the code meant UTC, and that comparisons with naive datetimes are updated"
stability: preview
ported_from: [ruff/DTZ005]
since: 0.5.0
---

`datetime.datetime.now()` is given a time zone.

**Why:** Without one it returns a naive local time.

```snipe
match:
  kind: call
  all:
  - has: {field: function, regex: ^datetime\.datetime\.now$}
  - has: {field: arguments, regex: '^\(\s*\)$|^\(\s*(tz\s*=\s*)?None\s*\)$'}
message:
  what: "`$$MATCH` is called without a time zone"
  why: "Without one it returns a naive local time, so the result depends on the machine and cannot be compared safely with aware datetimes"
  after_fix: "`tz=datetime.timezone.utc` makes the result timezone-aware in UTC; check that UTC was meant, and update comparisons with naive datetimes, which now raise"
fix: datetime.datetime.now(tz=datetime.timezone.utc)
```

## Examples

### Python

#### Don't

```python
now = datetime.datetime.now()
```

#### Do

```python
now = datetime.datetime.now(tz=datetime.timezone.utc)
```
