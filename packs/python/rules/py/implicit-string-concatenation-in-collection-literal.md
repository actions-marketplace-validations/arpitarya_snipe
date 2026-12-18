---
id: py/implicit-string-concatenation-in-collection-literal
title: "Parenthesize implicit concatenation in a list"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/ISC004]
since: 0.5.0
---

Two adjacent string literals inside a list, tuple or set literal are wrapped in parentheses.

**Why:** Unwrapped, they read like a missing comma — which they usually are.

```snipe
match:
  kind: concatenated_string
  inside: {any: [{kind: list}, {kind: set}, {kind: tuple}]}
message:
  what: "Two adjacent string literals sit inside a list, tuple or set literal (line $$LINE)"
  why: "Unwrapped, they read like a missing comma, which they usually are, and the collection then has one item fewer than it looks"
  after_fix: "Parentheses go around the pair, so the joined string is plainly one item and the value is the same; if a comma was missing, add it instead"
fix: "($$MATCH)"
```

## Examples

### Python

#### Don't

```python
names = ["a", "b" "c"]
```

#### Do

```python
names = ["a", ("b" "c")]
```
