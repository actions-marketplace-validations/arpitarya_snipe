---
id: py/undocumented-public-init
title: "A public class's __init__ has a docstring"
languages: [python]
exclude: ["**/*.pyi"]
fix: manual
fix_reason: "what the code does, in words, is the author's"
fix_exception: authored
stability: preview
ported_from: [ruff/D107]
since: 0.5.0
---

The `__init__` of a public class has a docstring.

**Why:** A docstring is what `help()`, editors and generated documentation show; a public name without one makes its reader guess.

```snipe
match:
  kind: function_definition
  has: {field: name, regex: '^__init__$'}
  any:
    - inside: {kind: block, inside: {kind: class_definition, has: {field: name, pattern: $C, regex: '^[^_]'}, any: [{inside: {kind: module}}, {inside: {kind: decorated_definition, inside: {kind: module}}}]}}
    - inside: {kind: decorated_definition, inside: {kind: block, inside: {kind: class_definition, has: {field: name, pattern: $C, regex: '^[^_]'}, any: [{inside: {kind: module}}, {inside: {kind: decorated_definition, inside: {kind: module}}}]}}}
  all:
    - not: {has: {field: body, has: {nthChild: 1, kind: expression_statement, has: {nthChild: 1, any: [{kind: string}, {kind: concatenated_string}]}}}}
    - not: {inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@((typing\.)?(overload|override)|\w+\.(setter|deleter))$'}}}
message:
  what: "The `__init__` of the public class `$C` has no docstring"
  why: "`help()` and editors show the `__init__` docstring as the way to construct the class; without one callers must read the body to learn what the arguments mean"
  after_fix: "Write a docstring as the first statement of `__init__` saying what the arguments are and what the object starts as; the code is unchanged"
```

## How to fix

1. Write a docstring as the first statement: one line saying what it does, then a blank line and the details if any.

## Examples

### Python

#### Don't

```python
class Store:
    """The users, keyed by id."""

    def __init__(self, path):
        self.path = path
```

#### Do

```python
class Store:
    """The users, keyed by id."""

    def __init__(self, path):
        """Open the store kept at `path`."""
        self.path = path
```
