---
id: py/unnecessary-nested-literal
title: "Literal[a, b], not Literal[a, Literal[b]]"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/RUF041]
since: 0.5.0
---

A `Literal[...]` is not nested inside another `Literal[...]`.

**Why:** Nested literals flatten to the same type; the nesting is noise.

```snipe
match:
  kind: subscript
  regex: '^(typing\.)?Literal\['
  has: {kind: subscript, regex: '^(typing\.)?Literal\[', pattern: $N, has: {field: subscript, pattern: $V}}
  not: {inside: {kind: subscript, regex: '^(typing\.)?Literal\['}}
message:
  what: "`$N` is a `Literal` nested inside another `Literal`"
  why: "Nested literals flatten to the same type, so the inner one adds noise a reader must unwrap"
  after_fix: "The inner `Literal[...]` is replaced by its value `$V`; the type is the same for checkers"
fix:
  - replace: {target: $N, with: "$V"}
```

## Examples

### Python

#### Don't

```python
Mode = Literal["r", Literal["w"]]
```

#### Do

```python
Mode = Literal["r", "w"]
```
