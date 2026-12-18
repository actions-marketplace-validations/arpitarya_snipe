---
id: pandas/pandas-use-of-dot-at
title: ".loc, not .at"
languages: [python]
fix: suggest
fix_reason: "`.loc` returns more than one value where `.at` would fail; confirm the lookup"
stability: preview
ported_from: [ruff/PD008]
since: 0.5.0
---

Values are read with `.loc`, not `.at`.

**Why:** `.loc` does everything `.at` does and more; one accessor reads more consistently.

```snipe
match:
  kind: attribute
  all:
  - pattern: $O.at
  - inside: {kind: subscript, field: value}
  - inside:
      kind: module
      stopBy: end
      has:
        any:
        - {kind: import_statement}
        - {kind: import_from_statement}
        regex: ^(import|from)\s+pandas\b
message:
  what: "`$O.at` reads a value with the narrow `.at` accessor"
  why: "`.at` reads a single cell and fails on anything else, while `.loc` does the same and more, so having both accessors in one code base makes it harder to read"
  after_fix: "`.loc` returns the same value for a single cell; a lookup that matched more than one row would now return several values and not fail, so confirm the lookup is a single cell"
fix: "$O.loc"
```

## Examples

### Python

#### Don't

```python
import pandas as pd
v = df.at[0, 'a']
```

#### Do

```python
import pandas as pd
v = df.loc[0, 'a']
```
