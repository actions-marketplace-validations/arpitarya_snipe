---
id: py/deprecated-c-element-tree
title: "xml.etree.ElementTree, not cElementTree"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP023]
since: 0.5.0
---

`xml.etree.cElementTree` is imported as `xml.etree.ElementTree`.

**Why:** `cElementTree` was removed in Python 3.9.

```snipe
match:
  kind: dotted_name
  regex: '^xml\.etree\.cElementTree$'
  inside: {any: [{kind: import_statement}, {kind: import_from_statement}, {kind: aliased_import, inside: {kind: import_statement}}]}
message:
  what: "`$$MATCH` is imported but no longer exists"
  why: "`xml.etree.cElementTree` was removed in Python 3.9, so this import raises an ImportError on a current interpreter"
  after_fix: "`xml.etree.ElementTree` is the same module API and uses the fast C code when it is available, so the import works on current Python with the same behaviour"
fix: "xml.etree.ElementTree"
```

## Examples

### Python

#### Don't

```python
import xml.etree.cElementTree as ET
```

#### Do

```python
import xml.etree.ElementTree as ET
```
