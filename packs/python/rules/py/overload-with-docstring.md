---
id: py/overload-with-docstring
title: "An @overload has no docstring"
languages: [python]
fix: suggest
fix_reason: "the docstring becomes `...`; its text belongs on the implementation, where it is shown"
stability: preview
ported_from: [ruff/D418]
since: 0.5.0
---

A function marked `@overload` has no docstring: the implementation carries it.

**Why:** Only the implementation's docstring is what `help()` shows; text on an overload is never read.

```snipe
match:
  kind: expression_statement
  nthChild: 1
  has: {nthChild: 1, kind: string}
  inside:
    kind: block
    inside:
      kind: function_definition
      inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@(typing\.)?overload$'}}
message:
  what: "An `@overload` function carries a docstring (line $$LINE)"
  why: "Only the implementation's docstring is shown by `help()`; text on an overload is never read, so the explanation is lost"
  after_fix: "The docstring becomes `...`, so its text is deleted from the overload; move it onto the implementation, where it is shown, or it is lost"
fix: "..."
```

## Examples

### Python

#### Don't

```python
@overload
def get(key: int) -> int:
    """Get by number."""
```

#### Do

```python
@overload
def get(key: int) -> int:
    ...
```
