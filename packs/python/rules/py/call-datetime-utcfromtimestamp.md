---
id: py/call-datetime-utcfromtimestamp
title: "fromtimestamp(ts, tz=utc), not utcfromtimestamp(ts)"
languages: [python]
fix: suggest
fix_reason: "the result becomes timezone-aware, which changes comparisons with naive datetimes"
stability: preview
ported_from: [ruff/DTZ004]
since: 0.5.0
---

`datetime.datetime.utcfromtimestamp(ts)` is written `datetime.datetime.fromtimestamp(ts, tz=datetime.timezone.utc)`.

**Why:** `utcfromtimestamp` returns a naive datetime that most code then treats as local time; it is deprecated.

```snipe
match:
  pattern: datetime.datetime.utcfromtimestamp($T)
message:
  what: "`datetime.datetime.utcfromtimestamp($T)` returns a naive datetime for `$T`"
  why: "The result has no zone and most code then treats it as local time, so it is off by the machine's offset; the function is also deprecated"
  after_fix: "`fromtimestamp($T, tz=datetime.timezone.utc)` returns the same instant as an aware UTC datetime; comparisons with naive datetimes now raise `TypeError` and need updating"
fix: "datetime.datetime.fromtimestamp($T, tz=datetime.timezone.utc)"
```

## Examples

### Python

#### Don't

```python
when = datetime.datetime.utcfromtimestamp(ts)
```

#### Do

```python
when = datetime.datetime.fromtimestamp(ts, tz=datetime.timezone.utc)
```
