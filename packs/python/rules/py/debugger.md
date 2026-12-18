---
id: py/debugger
title: "No debugger calls"
languages: [python]
fix: suggest
fix_reason: "the call is removed; review that it was not meant to stay"
stability: preview
ported_from: [ruff/T100, pylint/forgotten-debug-statement]
since: 0.5.0
---

`breakpoint()`, `pdb.set_trace()`, `ipdb.set_trace()` and similar debugger calls are removed.

**Why:** Left in, they stop the program waiting for a debugger.

```snipe
match:
  kind: expression_statement
  has: {kind: call, nthChild: 1, has: {field: function, regex: '^(breakpoint|(pdb|ipdb|pudb|pdbr|celery\.contrib\.rdb|debugpy|ptvsd)\.(set_trace|post_mortem|breakpoint|wait_for_client)|rdb\.set_trace)$'}}
  not: {inside: {kind: block, not: {has: {nthChild: 2}}}}
message:
  what: "`$$MATCH` is a debugger call"
  why: "Left in, it stops the program waiting for a debugger, which hangs a server or a job that has no terminal attached"
  after_fix: "The call is removed and the program runs through; check it was not meant to stay, because the stop is gone for good"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
def f(x):
    breakpoint()
    return x
```

#### Do

```python
def f(x):
    return x
```
