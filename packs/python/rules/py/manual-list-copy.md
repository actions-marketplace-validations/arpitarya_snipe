---
id: py/manual-list-copy
title: "A loop that appends every item is extend"
languages: [python]
fix: suggest
fix_reason: "the loop becomes one `extend` call; the loop variable is no longer bound after it"
stability: preview
ported_from: [ruff/PERF402]
since: 0.5.0
---

A `for` loop whose body is only `result.append(x)`, `x` being the loop variable, is written `result.extend(items)`.

**Why:** `extend` (or `list(items)`) copies in one call and says so.

```snipe
match:
  kind: for_statement
  all:
    - has: {field: left, kind: identifier, pattern: $X}
    - has: {field: right, pattern: $Y}
    - not: {has: {kind: else_clause}}
    - not: {regex: '^async'}
    - has:
        field: body
        all:
          - has: {nthChild: 1, kind: expression_statement, has: {kind: call, pattern: $R.append($X)}}
          - not: {has: {nthChild: 2}}
message:
  what: "This loop appends every item of `$Y` to `$R` one by one"
  why: "A loop whose only job is to append each item copies the sequence one call at a time, where `extend` copies it in one call and says so"
  after_fix: "The loop becomes `$R.extend($Y)`; the same items land in `$R`, but the loop variable `$X` is no longer bound after it, so check it is not read later"
fix: "$R.extend($Y)"
```

## Examples

### Python

#### Don't

```python
for u in users:
    out.append(u)
```

#### Do

```python
out.extend(users)
```
