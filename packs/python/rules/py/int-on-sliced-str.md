---
id: py/int-on-sliced-str
title: "int(s, 0), not int(s[2:], 16)"
languages: [python]
fix: suggest
fix_reason: "base 0 also accepts the other prefixes and underscores"
stability: preview
ported_from: [ruff/FURB166]
since: 0.5.0
---

`int(s[2:], 16)` (stripping a `0x` prefix) is written `int(s, 0)`.

**Why:** Base 0 reads the prefix itself.

```snipe
match:
  any:
    - pattern: int($S[2:], 16)
    - pattern: int($S[2:], 8)
    - pattern: int($S[2:], 2)
message:
  what: "`$S` has its two-character prefix sliced off before `int` reads it in a fixed base"
  why: "`int` with base 0 reads the `0x`, `0o` or `0b` prefix itself, so cutting it off by hand is extra code that also breaks on a string with no prefix"
  after_fix: "`int($S, 0)` replaces the slice and the base; the value is the same for a prefixed string, but base 0 also accepts other prefixes and underscores, so inputs that failed before may now parse"
fix: "int($S, 0)"
```

## Examples

### Python

#### Don't

```python
n = int(text[2:], 16)
```

#### Do

```python
n = int(text, 0)
```
