---
id: pandas/pandas-use-of-dot-stack
title: "melt, not stack"
languages: [python]
fix: manual
fix_reason: "`melt` takes different arguments, chosen by the author"
fix_exception: value
stability: preview
ported_from: [ruff/PD013]
since: 0.5.0
---

`.melt()` is used instead of `.stack()`.

**Why:** `melt` names its id and value columns explicitly; `stack` moves data into the index.

```snipe
match:
  pattern: $X.stack($$$A)
  inside: { kind: module, stopBy: end, has: { any: [{kind: import_statement}, {kind: import_from_statement}], regex: '^(import|from)\s+pandas\b' } }
message:
  what: "`$X.stack()` moves columns into the index with `.stack()`"
  why: "`stack` hides the columns in a MultiIndex, so later code has to unstack or index by level, while `melt` names its id and value columns explicitly in a flat frame"
  after_fix: "You rewrite it with `.melt(id_vars=..., value_vars=...)` and choose the columns; the result is a flat frame, not a Series with a MultiIndex, so code that reads it must change too"
```

## How to fix

1. Rewrite with `.melt(id_vars=…, value_vars=…)`.

## Examples

### Python

#### Don't

```python
import pandas as pd
long = df.stack()
```

#### Do

```python
import pandas as pd
long = df.melt(id_vars=['d'])
```
