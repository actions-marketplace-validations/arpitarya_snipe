---
id: py/unnecessary-builtin-import
title: "No importing builtins"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP029]
since: 0.5.0
---

`from builtins import ...` and `from six.moves import ...` of names Python 3 has built in are removed.

**Why:** The names are already available.

```snipe
match:
  kind: import_from_statement
  regex: '^from\s+(builtins|six\.moves|io)\s+import\s+(open|str|bytes|range|map|filter|zip|input|object|int|chr|dict|list|round|super|pow|next|ascii|oct|hex)(\s*,\s*(open|str|bytes|range|map|filter|zip|input|object|int|chr|dict|list|round|super|pow|next|ascii|oct|hex))*$'
  not: {regex: '^from\s+io\s+import\s+(?:[a-z, ]*[^o, ][a-z]*)'}
message:
  what: "`$$MATCH` imports names Python 3 already provides"
  why: "The names are builtins, so the import does nothing and suggests a Python 2 compatibility layer that is no longer needed"
  after_fix: "The import line is removed; the builtins of the same names are used instead, so behaviour does not change"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
from builtins import str, range
x = str(1)
```

#### Do

```python
x = str(1)
```
