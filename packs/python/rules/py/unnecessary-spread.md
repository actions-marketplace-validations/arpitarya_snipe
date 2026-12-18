---
id: py/unnecessary-spread
title: "No spread of a dict literal"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/PIE800]
since: 0.5.0
---

`{**a, **{"b": 1}}` is written `{**a, "b": 1}` (a spread literal of one entry; Ruff also inlines longer ones).

**Why:** The inner literal's entries can be written in place.

```snipe
match:
  kind: dictionary_splat
  has: {kind: dictionary, has: {kind: pair, pattern: $P}, not: {has: {any: [{kind: dictionary_splat}, {kind: pair, nthChild: 2}, {kind: comment}]}}}
  inside: {kind: dictionary}
message:
  what: "`**{$P}` spreads a dict literal that holds a single entry"
  why: "The inner literal's entry can be written directly in the outer dict, so the spread builds a throw-away dict and makes the line harder to read for no gain"
  after_fix: "The entry `$P` is written in place without `**{}`; the resulting dict is the same, so behaviour does not change"
fix: "$P"
```

## Examples

### Python

#### Don't

```python
opts = {**base, **{"debug": True}}
```

#### Do

```python
opts = {**base, "debug": True}
```
