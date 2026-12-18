---
id: py/check-and-remove-from-set
title: "s.discard(x), not if x in s: s.remove(x)"
languages: [python]
fix: suggest
fix_reason: "the same for a set; another type may lack `discard`"
stability: preview
ported_from: [ruff/FURB132]
since: 0.5.0
---

`if x in s: s.remove(x)` is written `s.discard(x)`.

**Why:** One call does the check and the removal.

```snipe
match:
  kind: if_statement
  pattern: |
    if $X in $S:
        $S.remove($X)
  not: {has: {any: [{kind: else_clause}, {kind: elif_clause}]}}
message:
  what: "`if $X in $S:` guards `$S.remove($X)`"
  why: "Both lines look `$X` up in the set, and the check exists only to avoid the KeyError that `remove` raises on a missing item; `discard` does that in one call"
  after_fix: "`$S.discard($X)` does the check and the removal in one call with the same result on a set; if `$S` is another type it may have no `discard`"
fix: "$S.discard($X)"
```

## Examples

### Python

#### Don't

```python
if name in seen:
    seen.remove(name)
```

#### Do

```python
seen.discard(name)
```
