---
id: py/single-item-membership-test
title: "x == y, not x in (y,)"
languages: [python]
fix: suggest
fix_reason: "`in` also matches by identity, `==` only by equality"
stability: preview
ported_from: [ruff/FURB171]
since: 0.5.0
---

Membership in a one-item literal, `x in (y,)` or `x in [y]`, is written `x == y`.

**Why:** A one-item collection is just a comparison.

```snipe
match:
  kind: comparison_operator
  any:
    - pattern: $X in ($Y,)
    - pattern: $X in [$Y]
message:
  what: "`$X` is tested for membership in a collection holding only `$Y`"
  why: "A one-item collection is a roundabout equality test, and it builds a tuple or list just to compare against one value"
  after_fix: "The test becomes `$X == $Y`; `in` also accepts an identical object that is not equal to itself (such as `nan`), which `==` does not, so check any such value"
fix: "$X == $Y"
```

## Examples

### Python

#### Don't

```python
if mode in ("fast",):
    pass
```

#### Do

```python
if mode == "fast":
    pass
```
