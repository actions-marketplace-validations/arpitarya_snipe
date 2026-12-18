---
id: py/legacy-type-comment
title: "A stub annotates, not type-comments"
languages: [python]
files: ["**/*.pyi"]
fix: manual
fix_reason: "the comment's type moves into an annotation"
fix_exception: restructure
stability: preview
ported_from: [ruff/PYI033]
since: 0.5.0
---

A stub writes annotations, not `# type:` comments (a `# type: ignore` is not reported).

**Why:** Stubs are read by tools that support annotations; type comments are the Python 2 form.

```snipe
match:
  kind: comment
  regex: '^#\s*type:'
  not: {regex: '^#\s*type:\s*ignore'}
message:
  what: "`$$MATCH` is a `# type:` comment in a stub"
  why: "Type comments are the Python 2 way to annotate; stubs are read by tools that support real annotations, so the comment is a second, weaker form that can drift from the code"
  after_fix: "Move the type into an annotation such as `x: int` and delete the comment; which type belongs there is yours to decide, and tools then read it as a real annotation"
```

## How to fix

1. Move the type into an annotation (`x: int`) and delete the comment.

## Examples

### Python

#### Don't

```python path=api.pyi
x = 1  # type: int
```

#### Do

```python path=api.pyi
x: int
```
