---
id: py/verbose-decimal-constructor
title: "Decimal('1.5'), not Decimal('  1.5 ')"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/FURB157]
since: 0.5.0
---

`Decimal("5")` with an integer string is written `Decimal(5)`.

**Why:** An int converts exactly; the string adds a parse.

```snipe
match:
  kind: call
  all:
  - has: {field: function, regex: '^(decimal\.)?Decimal$', pattern: $F}
  - has:
      field: arguments
      regex: ^\(\s*["'][0-9]+["']\s*\)$
      has:
        kind: string
        has: {kind: string_content, pattern: $N}
message:
  what: "`$F(\"$N\")` builds a `Decimal` from the string of an integer"
  why: "An int converts to a `Decimal` exactly, and the string only adds a parse step and extra quotes"
  after_fix: "`$F($N)` replaces it; the `Decimal` value is the same, so behaviour does not change"
fix: $F($N)
```

## Examples

### Python

#### Don't

```python
price = Decimal("5")
```

#### Do

```python
price = Decimal(5)
```
