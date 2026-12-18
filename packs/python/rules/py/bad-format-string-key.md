---
id: py/bad-format-string-key
title: "A `%` format's dict keys are strings"
languages: [python]
fix: manual
fix_reason: "which name the key should have is in the format string, and only the author knows which field it was meant for"
fix_exception: value
stability: preview
ported_from: [pylint/bad-format-string-key]
since: 0.5.0
---

`"%(name)s" % {...}` looks fields up by string key, so a dict literal on the right with a key that is a number, `True`, `False` or `None` can never fill a field. A key that is not a constant is not read.

**Why:** The `%` operator raises `KeyError` for the field the key was meant to fill.

```snipe
match:
  kind: binary_operator
  all:
    - has: {field: left, kind: string, regex: '%\('}
    - has: {field: operator, regex: '^%$'}
    - has:
        field: right
        kind: dictionary
        has:
          kind: pair
          has:
            field: key
            any: [{kind: integer}, {kind: float}, {kind: "true"}, {kind: "false"}, {kind: none}]
message:
  what: "This `%(name)` format is filled from a dict whose key is not a string (line $$LINE)"
  why: "A `%(name)s` field looks its value up by string key, so a number, `True`, `False` or `None` key can never fill it and the `%` raises `KeyError`"
  after_fix: "You change the key to the field's name written as a string; the format then finds its value instead of raising, so the line runs and prints the text"
```

## How to fix

1. Use the field's name, as a string, for the key.

## Examples

### Python

#### Don't

```python
text = "%(count)d items" % {1: n}
```

#### Do

```python
text = "%(count)d items" % {"count": n}
```
