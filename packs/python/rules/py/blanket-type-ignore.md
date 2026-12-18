---
id: py/blanket-type-ignore
title: "type: ignore names its error codes"
languages: [python]
fix: manual
fix_reason: "the error codes to name are the type checker's, not in the source"
fix_exception: value
stability: preview
ported_from: [ruff/PGH003]
since: 0.5.0
---

A `# type: ignore` comment names the errors it silences: `# type: ignore[attr-defined]`.

**Why:** A blanket ignore also hides every new error on the line.

```snipe
match:
  kind: comment
  regex: 'type:\s*ignore\s*($|#)'
message:
  what: "`$$MATCH` silences every type error on its line"
  why: "A blanket ignore also hides every new type error on that line, including real bugs added later"
  after_fix: "You name the error codes the checker reports (`# type: ignore[attr-defined]`); only those stay silent, so other errors on the line appear and may need fixing"
```

## How to fix

1. Run the type checker, and write the codes it reports: `# type: ignore[attr-defined]`.

## Examples

### Python

#### Don't

```python
x = load()  # type: ignore
```

#### Do

```python
x = load()  # type: ignore[no-untyped-call]
```
