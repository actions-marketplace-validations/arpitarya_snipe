---
id: py/format-string-without-interpolation
title: "No .format() on a string with no fields"
languages: [python]
fix: auto
fix_reason: "auto when `.format()` gets no arguments, so the result is the string itself"
stability: preview
ported_from: [pylint/format-string-without-interpolation]
since: 0.5.0
---

`"text".format()` on a string with no `{}` fields is written `"text"`.

**Why:** The call returns the string unchanged.

```snipe
match: {pattern: $S.format()}
constraints:
  S:
    kind: string
    all:
    - not: {regex: '[{}]'}
    - not: {regex: '^[rRbBuU]*[fF]'}
message:
  what: "`$S.format()` is called on a string that has no `{}` fields"
  why: "The call returns the string unchanged, so it costs a call and suggests that fields are filled in when none are"
  after_fix: "The call is dropped and `$S` stays; the string is the same, so behaviour does not change"
fix: $S
```

## Examples

### Python

#### Don't

```python
msg = "done".format()
```

#### Do

```python
msg = "done"
```
