---
id: py/invalid-pathlib-with-suffix
title: "with_suffix takes a leading dot"
languages: [python]
fix: suggest
fix_reason: "the suffix gains its dot, which is what `with_suffix` requires"
stability: preview
ported_from: [ruff/PTH210]
since: 0.5.0
---

`p.with_suffix("txt")` is written `p.with_suffix(".txt")`.

**Why:** Without the dot `with_suffix` raises ValueError.

```snipe
match:
  kind: string
  has: {kind: string_content, regex: '^[^.]', pattern: $C}
  inside: {kind: argument_list, regex: '^\(\s*["''][^"'']*["'']\s*\)$', inside: {kind: call, has: {field: function, regex: '\.with_suffix$'}}}
message:
  what: "`with_suffix` is given `$$MATCH`, which has no leading dot"
  why: "`with_suffix` requires the suffix to start with a dot and raises `ValueError: Invalid suffix` when it does not, so the call crashes"
  after_fix: "The suffix becomes `\".$C\"`, so the call succeeds; the resulting path is the one the dot-less form was meant to give"
fix: '".$C"'
```

## Examples

### Python

#### Don't

```python
out = path.with_suffix("txt")
```

#### Do

```python
out = path.with_suffix(".txt")
```
