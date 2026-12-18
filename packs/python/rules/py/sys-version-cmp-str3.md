---
id: py/sys-version-cmp-str3
title: "No comparing sys.version with a string"
languages: [python]
fix: manual
fix_reason: "the string becomes a tuple, which changes the comparison"
fix_exception: restructure
stability: preview
ported_from: [ruff/YTT103]
since: 0.5.0
---

`sys.version` is not compared with a version string such as `"3.6"`.

**Why:** Strings compare by character: `"3.10" < "3.6"`.

```snipe
match:
  kind: comparison_operator
  all:
  - has: {regex: ^sys\.version$}
  - has: {kind: string, regex: '^["'']\d\.'}
  - has: {field: operators, regex: '^[<>]=?$'}
message:
  what: "`$$MATCH` compares `sys.version` with a version string"
  why: "Strings compare by character, so `\"3.10\" < \"3.6\"` is true and the test picks the wrong branch on Python 3.10 and later"
  after_fix: "You compare `sys.version_info` with a tuple such as `(3, 6)`; the comparison then works on numbers and is correct for every version, but the string in the test has to be rewritten by hand"
```

## How to fix

1. Compare `sys.version_info` with a tuple: `sys.version_info >= (3, 6)`.

## Examples

### Python

#### Don't

```python
if sys.version >= "3.6":
    pass
```

#### Do

```python
if sys.version_info >= (3, 6):
    pass
```
