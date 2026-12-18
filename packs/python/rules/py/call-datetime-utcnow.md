---
id: py/call-datetime-utcnow
title: "datetime.now(timezone.utc), not utcnow()"
languages: [python]
fix: suggest
fix_reason: "the result becomes timezone-aware, which changes comparisons with naive datetimes"
stability: preview
ported_from: [ruff/DTZ003]
since: 0.5.0
---

`datetime.datetime.utcnow()` is written `datetime.datetime.now(datetime.timezone.utc)`.

**Why:** `utcnow()` returns a naive datetime that most code then treats as local time; it is deprecated.

```snipe
match:
  pattern: datetime.datetime.utcnow()
message:
  what: "`$$MATCH` returns a naive datetime holding UTC"
  why: "The result carries no zone and most code then treats it as local time, so it is off by the machine's offset; the function is also deprecated"
  after_fix: "`datetime.datetime.now(datetime.timezone.utc)` returns the same instant as an aware UTC datetime; comparisons with naive datetimes now raise `TypeError` and need updating"
fix: "datetime.datetime.now(datetime.timezone.utc)"
```

## Examples

### Python

#### Don't

```python
stamp = datetime.datetime.utcnow()
```

#### Do

```python
stamp = datetime.datetime.now(datetime.timezone.utc)
```
