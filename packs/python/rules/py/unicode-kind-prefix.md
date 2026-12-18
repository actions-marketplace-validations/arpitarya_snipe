---
id: py/unicode-kind-prefix
title: "No u prefix on strings"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP025, pylint/redundant-u-string-prefix]
since: 0.5.0
---

String literals do not carry the `u` prefix (the fix covers double-quoted strings).

**Why:** Every Python 3 string is Unicode.

```snipe
match:
  kind: string_start
  regex: '^[uU]"$'
message:
  what: "The string literal starts with the `$$MATCH` prefix"
  why: "Every Python 3 string is already Unicode, so the `u` prefix is a Python 2 leftover that suggests the string differs from its neighbours"
  after_fix: "The `u` is dropped and the string is unchanged; its value and type stay the same"
fix: '"'
```

## Examples

### Python

#### Don't

```python
name = u"bob"
```

#### Do

```python
name = "bob"
```
