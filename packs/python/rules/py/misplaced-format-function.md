---
id: py/misplaced-format-function
title: "format() on the string, not on print()"
languages: [python]
fix: suggest
fix_reason: "the formatted string is printed, which was meant; the call no longer raises"
stability: preview
ported_from: [pylint/misplaced-format-function]
since: 0.5.0
---

`print("{}").format(x)` is written `print("{}".format(x))`.

**Why:** `print` returns `None`, so `.format` on it raises AttributeError.

```snipe
match:
  pattern: print($S).format($$$A)
constraints:
  S: {kind: string}
message:
  what: "`.format` is called on the result of `print($S)`"
  why: "`print` returns `None`, so `.format(...)` on it raises AttributeError and the message is printed unformatted first"
  after_fix: "`print($S.format(...))` formats the string and then prints it, which was meant; the call no longer raises"
fix: "print($S.format($$$A))"
```

## Examples

### Python

#### Don't

```python
print("total: {}").format(n)
```

#### Do

```python
print("total: {}".format(n))
```
