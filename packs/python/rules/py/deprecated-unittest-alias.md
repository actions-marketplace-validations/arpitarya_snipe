---
id: py/deprecated-unittest-alias
title: "No deprecated unittest assert aliases"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/UP005]
since: 0.5.0
---

`assertEquals`, `failUnless` and the other deprecated `unittest` aliases are written by their current names (`assertEqual`, `assertTrue`).

**Why:** The aliases were removed in Python 3.12.

```snipe
match:
  kind: attribute
  pattern: $O.$M
  inside: {kind: call, field: function}
constraints:
  O: {regex: '^self$'}
  M: {regex: '^assertEquals$'}
message:
  what: "`$M` is a `unittest` alias that Python 3.12 removed"
  why: "The deprecated alias was removed in Python 3.12, so this call raises an AttributeError there and the test no longer runs"
  after_fix: "`assertEqual` is the same assertion under its current name, so the test behaves the same and works on 3.12"
fix: "$O.assertEqual"
```

## Examples

### Python

#### Don't

```python
class T(unittest.TestCase):
    def test(self):
        self.assertEquals(1, 1)
```

#### Do

```python
class T(unittest.TestCase):
    def test(self):
        self.assertEqual(1, 1)
```
