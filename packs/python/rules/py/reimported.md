---
id: py/reimported
title: "No module imported twice"
languages: [python]
fix: auto
stability: preview
ported_from: [pylint/reimported]
since: 0.5.0
---

An `import` statement identical to an earlier one in the same block is removed.

**Why:** The second import does nothing.

```snipe
match:
  any: [{kind: import_statement}, {kind: import_from_statement}]
  pattern: $I
  follows: {stopBy: end, any: [{kind: import_statement}, {kind: import_from_statement}], pattern: $I}
message:
  what: "`$I` repeats an import that appears earlier in the same block"
  why: "The second import does nothing, since the module is already bound, and a reader wonders what is meant to differ"
  after_fix: "The repeat is removed; the name stays bound by the first import, so behaviour is unchanged"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
import os
import sys
import os
```

#### Do

```python
import os
import sys
```
