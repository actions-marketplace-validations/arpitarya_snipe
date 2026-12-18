---
id: py/useless-with-lock
title: "No with on a fresh lock"
languages: [python]
fix: manual
fix_reason: "the lock must be created once and shared, which moves it out of the statement"
fix_exception: restructure
stability: preview
ported_from: [ruff/PLW2101]
since: 0.5.0
---

A `with` statement does not acquire a lock created in the same statement (`with threading.Lock():`).

**Why:** Each run makes a new lock that nothing else holds, so it protects nothing.

```snipe
match:
  kind: call
  has: {field: function, regex: '^(threading\.)?(Lock|RLock|Semaphore|BoundedSemaphore|Condition)$'}
  inside: {kind: with_item}
message:
  what: "`with $$MATCH` creates a new lock that nothing else can hold"
  why: "Each pass builds a fresh lock and takes it at once, so no other thread contends for it and the block is not protected at all"
  after_fix: "You create the lock once, at module or instance level, and use that shared lock in `with`; the block then really excludes other threads, which can change timing and expose waits that were hidden"
```

## How to fix

1. Create the lock once (at module or instance level) and use that lock in `with`.

## Examples

### Python

#### Don't

```python
def update():
    with threading.Lock():
        counter.add()
```

#### Do

```python
def update():
    with LOCK:
        counter.add()
```
