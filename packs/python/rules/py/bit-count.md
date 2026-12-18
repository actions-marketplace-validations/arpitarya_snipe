---
id: py/bit-count
title: "int.bit_count(), not bin(x).count('1')"
languages: [python]
fix: suggest
fix_reason: "`bit_count` needs Python 3.10 and an int"
stability: preview
ported_from: [ruff/FURB161]
since: 0.5.0
---

`bin(x).count("1")` is written `x.bit_count()` (Python 3.10+).

**Why:** `bit_count` counts set bits without building a string.

```snipe
match:
  pattern: bin($X).count("1")
constraints:
  X: {kind: identifier}
message:
  what: "`bin($X).count(\"1\")` builds a binary string just to count set bits"
  why: "`bin` allocates a string of every bit and `count` scans it, while `int.bit_count` counts the set bits directly and says what it does"
  after_fix: "`$X.bit_count()` returns the same number; it needs Python 3.10 or later and `$X` to be an `int`"
fix: "$X.bit_count()"
```

## Examples

### Python

#### Don't

```python
n = bin(mask).count("1")
```

#### Do

```python
n = mask.bit_count()
```
