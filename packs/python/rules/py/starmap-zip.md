---
id: py/starmap-zip
title: "map(f, a, b), not starmap(f, zip(a, b))"
languages: [python]
fix: suggest
fix_reason: "`map` stops at the shortest input just like `zip`, but a `zip(strict=True)` is not equivalent"
stability: preview
ported_from: [ruff/RUF058]
since: 0.5.0
---

`itertools.starmap(f, zip(a, b))` is written `map(f, a, b)`.

**Why:** `map` takes several iterables directly; the zip and unpacking are extra steps.

```snipe
match:
  any:
    - pattern: itertools.starmap($F, zip($$$A))
    - pattern: starmap($F, zip($$$A))
constraints:
  A: {not: {kind: keyword_argument}}
message:
  what: "`starmap($F, zip(...))` zips iterables only to unpack them into `$F`"
  why: "`map` takes several iterables directly, so the `zip` builds a tuple per item and `starmap` unpacks it again for no gain"
  after_fix: "`map($F, ...)` takes the iterables as separate arguments and stops at the shortest, as `zip` did; a `zip(strict=True)` is not equivalent, and `map` returns an iterator as `starmap` did"
fix: "map($F, $$$A)"
```

## Examples

### Python

#### Don't

```python
totals = list(itertools.starmap(add, zip(xs, ys)))
```

#### Do

```python
totals = list(map(add, xs, ys))
```
