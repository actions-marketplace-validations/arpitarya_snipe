---
id: pandas/pandas-use-of-dot-values
title: ".to_numpy, not .values"
languages: [python]
fix: suggest
fix_reason: "the receiver may be a dict-like whose `.values` is right; confirm before replacing"
stability: preview
ported_from: [ruff/PD011]
since: 0.5.0
---

`.to_numpy()` is used instead of the `.values` attribute.

**Why:** `.values` returns different types depending on the data (an array or an extension array); `.to_numpy()` always returns an array.

```snipe
match:
  pattern: $O.values
  not: { inside: { kind: call, field: function } }
  inside: { kind: module, stopBy: end, has: { any: [{kind: import_statement}, {kind: import_from_statement}], regex: '^(import|from)\s+pandas\b' } }
message:
  what: "`$O.values` reads the data with `.values`, whose type changes with the data"
  why: "`.values` returns a NumPy array for some data and an extension array for other data, so the code gets a different type depending on the column's dtype"
  after_fix: "`.to_numpy()` always returns a NumPy array, which is the same object for plain numeric data; if the receiver is a dict, whose `.values` is right, the change would break it, so confirm the receiver"
fix: "$O.to_numpy()"
```

## Examples

### Python

#### Don't

```python
import pandas as pd
arr = df['a'].values
```

#### Do

```python
import pandas as pd
arr = df['a'].to_numpy()
```
