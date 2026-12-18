---
id: py/undocumented-magic-method
title: "A magic method has a docstring"
languages: [python]
exclude: ["**/*.pyi"]
fix: manual
fix_reason: "what the code does, in words, is the author's"
fix_exception: authored
stability: preview
ported_from: [ruff/D105]
since: 0.5.0
---

A dunder method of a public class (`__eq__`, `__len__`, …), other than `__init__`, `__new__` and `__call__`, has a docstring.

**Why:** A docstring is what `help()`, editors and generated documentation show; a public name without one makes its reader guess.

```snipe
match:
  kind: function_definition
  has: {field: name, pattern: $N, regex: '^__\w+__$', not: {regex: '^__(init|new|call)__$'}}
  any:
    - inside: {kind: block, inside: {kind: class_definition, has: {field: name, regex: '^[^_]'}, any: [{inside: {kind: module}}, {inside: {kind: decorated_definition, inside: {kind: module}}}]}}
    - inside: {kind: decorated_definition, inside: {kind: block, inside: {kind: class_definition, has: {field: name, regex: '^[^_]'}, any: [{inside: {kind: module}}, {inside: {kind: decorated_definition, inside: {kind: module}}}]}}}
  all:
    - not: {has: {field: body, has: {nthChild: 1, kind: expression_statement, has: {nthChild: 1, any: [{kind: string}, {kind: concatenated_string}]}}}}
    - not: {inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@((typing\.)?(overload|override)|\w+\.(setter|deleter))$'}}}
message:
  what: "The magic method `$N` of a public class has no docstring"
  why: "`help()`, editors and generated docs show the docstring; without one a reader must read the body to learn what the operator or hook does for this class"
  after_fix: "Write a docstring as the first statement of `$N` saying what it does for this class; the code is unchanged and `help()` and editors then show the text"
```

## How to fix

1. Write a docstring as the first statement: one line saying what it does, then a blank line and the details if any.

## Examples

### Python

#### Don't

```python
class Money:
    """An amount in one currency."""

    def __eq__(self, other):
        return self.cents == other.cents
```

#### Do

```python
class Money:
    """An amount in one currency."""

    def __eq__(self, other):
        """Compare amounts in cents."""
        return self.cents == other.cents
```
