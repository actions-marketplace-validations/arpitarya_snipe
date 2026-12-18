---
id: py/regex-flag-alias
title: "re.IGNORECASE, not re.I"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/FURB167]
since: 0.5.0
---

`re.I`, `re.M`, `re.S`, `re.X`, `re.A`, `re.L` and `re.U` are written by their full names. The fix covers `re.I`.

**Why:** The full name says what the flag does.

```snipe
match:
  kind: attribute
  regex: '^re\.I$'
message:
  what: "`$$MATCH` is the one-letter alias of `re.IGNORECASE`"
  why: "The alias does not say what the flag does, so a reader has to know it or look it up"
  after_fix: "`re.IGNORECASE` is the same flag with the same value; only the spelling changes"
fix: "re.IGNORECASE"
```

## Examples

### Python

#### Don't

```python
pat = re.compile("a", re.I)
```

#### Do

```python
pat = re.compile("a", re.IGNORECASE)
```
