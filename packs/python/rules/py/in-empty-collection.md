---
id: py/in-empty-collection
title: "No membership test on an empty literal"
languages: [python]
fix: manual
fix_reason: "the test is always False (or always True for `not in`); what was meant is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/RUF060]
since: 0.5.0
---

`x in []`, `x in ()`, `x in {}` and `x in ""` are reported.

**Why:** The result is constant; the collection was probably meant to hold something.

```snipe
match:
  kind: comparison_operator
  regex: '\s(not\s+)?in\s+(\[\s*\]|\(\s*\)|\{\s*\}|""|''''|set\(\s*\)|list\(\s*\)|dict\(\s*\)|tuple\(\s*\))$'
message:
  what: "`$$MATCH` tests membership in an empty literal"
  why: "Nothing is ever in an empty collection, so the test is always False (always True with `not in`) and the branch it guards either never runs or always runs; the collection was probably meant to hold something"
  after_fix: "Fill in the collection that was meant, or delete the test; the condition then depends on real values instead of being fixed in advance"
```

## How to fix

1. Fill in the collection, or remove the test.

## Examples

### Python

#### Don't

```python
if mode in []:
    run()
```

#### Do

```python
if mode in ["fast", "slow"]:
    run()
```
