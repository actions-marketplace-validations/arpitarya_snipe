---
id: py/pytest-unittest-raises-assertion
title: "pytest.raises, not self.assertRaises"
languages: [python]
fix: suggest
fix_reason: "the context manager's result is pytest's `ExceptionInfo`, not unittest's context"
stability: preview
ported_from: [ruff/PT027]
since: 0.5.0
---

`with self.assertRaises(E):` is written `with pytest.raises(E):`.

**Why:** One idiom across a pytest suite.

```snipe
match:
  kind: call
  pattern: self.assertRaises($E)
  inside: {kind: with_item}
message:
  what: "`self.assertRaises($E)` is the unittest form of `pytest.raises`"
  why: "The suite mixes two idioms for the same check, and `pytest.raises` also takes `match=` to check the message"
  after_fix: "`pytest.raises($E)` replaces it and the test still passes only when `$E` is raised; a name bound with `as` is pytest's `ExceptionInfo` (read `.value`), not unittest's context"
fix: "pytest.raises($E)"
```

## Examples

### Python

#### Don't

```python
class T(unittest.TestCase):
    def test(self):
        with self.assertRaises(ValueError):
            int("x")
```

#### Do

```python
class T(unittest.TestCase):
    def test(self):
        with pytest.raises(ValueError):
            int("x")
```
