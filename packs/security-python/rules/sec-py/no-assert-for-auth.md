---
id: sec-py/no-assert-for-auth
title: "`assert` is not an access check"
languages: [python]
exclude: ["**/tests/**", "**/test/**", "**/test_*.py", "**/*_test.py", "**/*_tests.py", "**/tests.py", "**/conftest.py"]
fix: suggest
fix_reason: "the edit raises AssertionError so the check survives `python -O`, which changes behaviour on purpose; the reviewer confirms it and may pick the framework's exception (PermissionDenied, 403) instead"
stability: preview
ported_from: [bandit/B101, ruff/S101]
security: { cwe: [703], owasp: ["A10:2025"], severity: medium }
since: 0.2.0
---

A permission, role or authentication test is not written as an `assert`.

**Why:** `python -O` removes every `assert`, so the check disappears in an optimised run (CWE-703).

```snipe
match:
  all:
    - { kind: assert_statement }
    - any:
        - all:
            - { pattern: $S1 }
            - { has: { nthChild: 1, pattern: $X } }
            - not: { has: { nthChild: 2 } }
        - all:
            - { pattern: $S2 }
            - { has: { nthChild: 1, pattern: $X } }
            - { has: { nthChild: 2, pattern: $M } }
    - regex: '(?i)(is_authenticated|is_admin|is_staff|is_superuser|has_perm|has_permission|permission|authorized|authenticated|is_owner|\.role\b|\.roles\b|current_user|user\.id\s*==)'
message:
  what: "`assert $X` is the only guard on an access check"
  why: "`python -O` strips every `assert`, so the permission or login test disappears in an optimised run and the code behind it is open to everyone (CWE-703)"
  after_fix: "Becomes `if not ($X): raise AssertionError`, which stays in place under `python -O` and raises the same kind of error; pick the framework's exception (`PermissionDenied`, `HTTPException`) so the client gets the right status"
fix:
  - replace: { target: $S1, with: 'if not ($X): raise AssertionError' }
  - replace: { target: $S2, with: 'if not ($X): raise AssertionError($M)' }
```

## How to fix

1. Replace it with `if not user.is_authenticated: raise PermissionDenied`.
2. Use your framework's decorator (`@login_required`, `Depends(...)`) where one fits.

## Examples

### Python

#### Don't

```py
def delete(request, item):
    assert request.user.is_staff
```

#### Fixed

```py
def delete(request, item):
    if not (request.user.is_staff): raise AssertionError
```

#### Do

```py
from django.core.exceptions import PermissionDenied


def delete(request, item):
    if not request.user.is_staff:
        raise PermissionDenied
```
