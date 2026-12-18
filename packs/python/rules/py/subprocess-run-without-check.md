---
id: py/subprocess-run-without-check
title: "subprocess.run says check="
languages: [python]
fix: suggest
fix_reason: "`check=False` keeps today's behaviour; say `True` instead if failures should raise"
stability: preview
ported_from: [ruff/PLW1510, pylint/subprocess-run-check]
since: 0.5.0
---

`subprocess.run` is called with an explicit `check=`.

**Why:** Without it a failing command returns quietly; stating `check` makes the choice visible.

```snipe
match:
  pattern: subprocess.run($$$A)
  has:
    field: arguments
    all:
    - not:
        has:
          kind: keyword_argument
          has: {field: name, regex: ^check$}
    - not:
        has:
          any:
          - {kind: dictionary_splat}
          - {kind: list_splat}
    - has: {nthChild: 1}
message:
  what: "`subprocess.run($$$A)` does not say what a failing command does"
  why: "Without `check=` a command that exits with an error returns quietly, so the failure goes unnoticed unless the return code is read; naming `check` makes the choice visible"
  after_fix: "`check=False` is added, which keeps today's behaviour; change it to `True` if a failing command should raise `CalledProcessError`"
fix: subprocess.run($$$A, check=False)
```

## Examples

### Python

#### Don't

```python
subprocess.run(["ls"])
```

#### Do

```python
subprocess.run(["ls"], check=False)
```
