---
id: py/unnecessary-literal-set
title: "A set literal, not set([...])"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/C405]
since: 0.5.0
---

`set([1, 2])` and `set((1, 2))` are written `{1, 2}`.

**Why:** The literal builds the set directly.

```snipe
match:
  any:
    - pattern: set([$A, $$$B])
    - pattern: set(($A, $$$B))
message:
  what: "`$$MATCH` builds a throwaway list or tuple to make a set"
  why: "The list or tuple is built just so `set` can read it and copy its items; a set literal builds the set directly"
  after_fix: "It becomes a set literal with the same items, `{$A, ...}`; the set is the same"
fix: "{$A, $$$B}"
```

## Examples

### Python

#### Don't

```python
tags = set(["a", "b"])
```

#### Do

```python
tags = {"a", "b"}
```
