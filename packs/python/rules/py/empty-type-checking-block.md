---
id: py/empty-type-checking-block
title: "No empty TYPE_CHECKING block"
languages: [python]
fix: auto
on_edit: false
fix_reason: "Deletes a placeholder still being filled in, so save and the agent hook leave it for snipe fix."
stability: preview
ported_from: [ruff/TC005]
since: 0.5.0
---

An `if TYPE_CHECKING:` block whose body is only `pass` is removed.

**Why:** It imports nothing.

```snipe
match:
  kind: if_statement
  all:
  - has: {field: condition, regex: '^(typing\.)?TYPE_CHECKING$'}
  - has: {field: consequence, regex: ^(pass|\.\.\.)$}
  - not:
      has:
        any:
        - {kind: else_clause}
        - {kind: elif_clause}
message:
  what: "This `TYPE_CHECKING` block holds only `pass` or `...` (line $$LINE)"
  why: "The block imports nothing, so it only suggests that type-only imports belong here and adds a branch that does nothing"
  after_fix: "The whole `if TYPE_CHECKING:` block is deleted; nothing ran in it, so behaviour is the same"
fix: [remove]
```

## Examples

### Python

#### Don't

```python
if TYPE_CHECKING:
    pass
x = 1
```

#### Do

```python
x = 1
```
