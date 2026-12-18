---
id: py/pytest-incorrect-pytest-import
title: "pytest is imported as pytest"
languages: [python]
fix: manual
fix_reason: "every use of the imported names is rewritten as `pytest.<name>`"
fix_exception: restructure
stability: preview
ported_from: [ruff/PT013]
since: 0.5.0
---

pytest is imported with `import pytest`: not `import pytest as pt`, and not `from pytest import fixture`.

**Why:** One spelling, `pytest.fixture`, `pytest.raises`, keeps test files consistent and greppable.

```snipe
match:
  any:
    - kind: aliased_import
      has: {field: name, regex: '^pytest$'}
      inside: {kind: import_statement}
    - kind: import_from_statement
      has: {field: module_name, regex: '^pytest$'}
message:
  what: "`$$MATCH` imports pytest in a form other than `import pytest`"
  why: "An alias or a from-import turns `pytest.fixture` into `pt.fixture` or a bare `fixture`, so the one spelling that keeps test files consistent and greppable is lost"
  after_fix: "`import pytest` replaces it and each use is written `pytest.<name>`; behaviour is the same, but every use of the imported names has to be rewritten by hand"
```

## How to fix

1. Replace the import with `import pytest` and write each use as `pytest.<name>`.

## Examples

### Python

#### Don't

```python
from pytest import fixture
```

#### Do

```python
import pytest
```
