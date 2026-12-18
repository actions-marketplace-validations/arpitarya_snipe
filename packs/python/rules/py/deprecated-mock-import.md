---
id: py/deprecated-mock-import
title: "unittest.mock, not mock"
languages: [python]
fix: suggest
fix_reason: "the standard-library module may differ from the installed backport's version"
stability: preview
ported_from: [ruff/UP026]
since: 0.5.0
---

`import mock` is written `from unittest import mock`.

**Why:** `mock` has been in the standard library since Python 3.3.

```snipe
match:
  kind: import_statement
  regex: '^import\s+mock$'
message:
  what: "`$$MATCH` imports the separate backport of `unittest.mock`"
  why: "`mock` has been in the standard library since Python 3.3, so the third-party package is an extra dependency that can drift from the standard one"
  after_fix: "`from unittest import mock` uses the standard module, so the dependency can go; its version may differ from the installed backport's, so tests that rely on newer backport features need a look"
fix: "from unittest import mock"
```

## Examples

### Python

#### Don't

```python
import mock
```

#### Do

```python
from unittest import mock
```
