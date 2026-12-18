---
id: py/subclass-builtin
title: "UserDict, not a dict subclass"
languages: [python]
fix: suggest
fix_reason: "`collections.UserDict` must be imported, and its `data` attribute replaces direct storage"
stability: preview
ported_from: [ruff/FURB189]
since: 0.5.0
---

A class that subclasses `dict` is written as a subclass of `collections.UserDict` (and `list`, `str` of `UserList`, `UserString`). The fix covers `dict`.

**Why:** The builtins' methods bypass overridden ones (`update` ignores your `__setitem__`); the `User*` classes don't.

```snipe
match:
  kind: identifier
  regex: '^dict$'
  inside: {kind: argument_list, regex: '^\(\s*dict\s*\)$', inside: {kind: class_definition, has: {field: name, pattern: $C}}}
message:
  what: "The class `$C` subclasses the builtin `dict`"
  why: "The builtin's methods do not call overridden ones, so `update` ignores your `__setitem__` and a custom rule is skipped on some paths; `UserDict` routes everything through the overrides"
  after_fix: "The base becomes `collections.UserDict`, which needs an import and keeps its items in `self.data`; overridden methods are now honoured by every operation, but `isinstance(x, dict)` is no longer true for the class"
fix: "collections.UserDict"
```

## Examples

### Python

#### Don't

```python
class Registry(dict):
    pass
```

#### Do

```python
class Registry(collections.UserDict):
    pass
```
