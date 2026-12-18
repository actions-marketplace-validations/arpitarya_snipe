---
id: django/django-non-leading-receiver-decorator
title: "@receiver is the first decorator"
languages: [python]
fix: suggest
fix_reason: "swapping the two decorators changes which function is connected; the reviewer confirms the wrapper order was not deliberate (offered only when `@receiver` is the second of exactly those two)"
stability: preview
ported_from: [ruff/DJ013]
since: 0.5.0
---

`@receiver` is the outermost (first) decorator of a signal handler.

**Why:** Django connects whatever `@receiver` wraps; below another decorator it connects the undecorated function and the other decorator never runs.

```snipe
match:
  kind: decorator
  regex: '^@(\w+\.)*receiver\b'
  inside: { kind: decorated_definition }
  any:
    - all:
        - nthChild: 2
        - follows: { kind: decorator, pattern: $FIRST, not: { regex: '^@(\w+\.)*receiver\b' } }
    - follows: { kind: decorator, stopBy: end, not: { regex: '^@(\w+\.)*receiver\b' } }
message:
  what: "`$$MATCH` is not the first decorator on this signal handler"
  why: "Django connects whatever `@receiver` wraps, so under another decorator it connects the undecorated function, and the other decorator never runs for signal calls"
  after_fix: "The two decorators swap places, so `@receiver` connects the fully decorated function and the other decorator now runs on signals; check that the old order was not chosen on purpose"
fix:
  - replace: { target: $FIRST, with: "$$MATCH" }
  - replace: "$FIRST"
```

## How to fix

1. Move `@receiver(...)` to the top of the decorator list.

## Examples

### Python

#### Don't

```python
@transaction.atomic
@receiver(post_save, sender=Book)
def on_save(sender, **kwargs):
    pass
```

#### Do

```python
@receiver(post_save, sender=Book)
@transaction.atomic
def on_save(sender, **kwargs):
    pass
```
