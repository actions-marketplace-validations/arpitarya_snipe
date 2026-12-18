---
id: py/sorted-min-max
title: "min(), not sorted()[0]"
languages: [python]
fix: suggest
fix_reason: "`min` returns the first of equal items, `sorted()[0]` may differ for unstable keys"
stability: preview
ported_from: [ruff/FURB192]
since: 0.5.0
---

`sorted(x)[0]` is written `min(x)` and `sorted(x)[-1]` `max(x)`. The fix covers `[0]`.

**Why:** One pass finds the smallest item; sorting does much more work.

```snipe
match:
  kind: subscript
  pattern: sorted($X)[0]
message:
  what: "`sorted($X)[0]` sorts all of `$X` to read its smallest item"
  why: "Sorting does the work of ordering every item (O(n log n)) when one pass (O(n)) finds the smallest, and the sorted copy is built and thrown away"
  after_fix: "`min($X)` returns the smallest item in one pass; for equal items `min` returns the first, which can differ from `sorted(...)[0]` when a key is not stable"
fix: "min($X)"
```

## Examples

### Python

#### Don't

```python
lowest = sorted(scores)[0]
```

#### Do

```python
lowest = min(scores)
```
