---
id: pandas/pandas-use-of-dot-pivot-or-unstack
title: "pivot_table, not pivot or unstack"
languages: [python]
fix: manual
fix_reason: "`pivot_table` needs an aggregation function the author chooses"
fix_exception: value
stability: preview
ported_from: [ruff/PD010]
since: 0.5.0
---

`.pivot_table()` is used instead of `.pivot()` or `.unstack()`.

**Why:** `pivot_table` handles duplicate entries with an explicit aggregation instead of raising.

```snipe
match:
  any:
    - pattern: $X.pivot($$$A)
    - pattern: $X.unstack($$$A)
  inside: { kind: module, stopBy: end, has: { any: [{kind: import_statement}, {kind: import_from_statement}], regex: '^(import|from)\s+pandas\b' } }
message:
  what: "`$X` is reshaped with `.pivot()` or `.unstack()`"
  why: "`pivot` raises a ValueError when the index and column pair has duplicates, and `unstack` fails the same way on a duplicated index, while `pivot_table` handles duplicates with an explicit aggregation"
  after_fix: "You rewrite it as `pivot_table(index=..., columns=..., values=..., aggfunc=...)` and choose the aggregation; duplicates are then combined by it where they used to raise, so the shape of the result can change"
```

## How to fix

1. Rewrite as `pivot_table(index=…, columns=…, values=…, aggfunc=…)`.

## Examples

### Python

#### Don't

```python
import pandas as pd
wide = df.pivot(index='d', columns='k', values='v')
```

#### Do

```python
import pandas as pd
wide = df.pivot_table(index='d', columns='k', values='v', aggfunc='sum')
```
