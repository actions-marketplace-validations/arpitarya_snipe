---
id: py/if-expr-with-twisted-arms
title: "a if a else b, not b if not a else a"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/SIM212]
since: 0.5.0
---

`b if not a else a` is written `a if a else b`.

**Why:** The negated test reads backwards.

```snipe
match:
  pattern: $B if not $A else $A
message:
  what: "`$B if not $A else $A` tests the negation of `$A` first"
  why: "The negated test makes the reader flip the arms in their head, which is a common place to misread which value wins"
  after_fix: "`$A if $A else $B` replaces it with the same result and no negation"
fix: "$A if $A else $B"
```

## Examples

### Python

#### Don't

```python
name = default if not given else given
```

#### Do

```python
name = given if given else default
```
