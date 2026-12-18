---
id: py/sys-version-cmp-str10
title: "No comparing sys.version with a one-digit string"
languages: [python]
fix: manual
fix_reason: "the string becomes a tuple, which changes the comparison"
fix_exception: restructure
stability: preview
ported_from: [ruff/YTT302]
since: 0.5.0
---

`sys.version` is not compared with a one-character string such as `"3"`.

**Why:** Strings compare by character, so the test breaks once the major version has two digits.

```snipe
match:
  kind: comparison_operator
  all:
  - has: {regex: ^sys\.version$}
  - has: {kind: string, regex: '^["'']\d["'']$'}
  - has: {field: operators, regex: '^[<>]=?$'}
message:
  what: "`$$MATCH` compares `sys.version` with a one-digit string"
  why: "Strings compare by character, so the test breaks once the major version has two digits: `\"10\" < \"3\"`"
  after_fix: "You compare `sys.version_info` with a tuple such as `(3,)`; the comparison then works on numbers and is correct for every version, but the string in the test has to be rewritten by hand"
```

## How to fix

1. Compare `sys.version_info` with a tuple: `sys.version_info >= (3,)`.

## Examples

### Python

#### Don't

```python
if sys.version >= "3":
    pass
```

#### Do

```python
if sys.version_info >= (3,):
    pass
```
