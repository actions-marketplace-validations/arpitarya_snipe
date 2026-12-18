---
id: py/blocking-sleep-in-async-function
title: "No time.sleep in an async function"
languages: [python]
fix: suggest
fix_reason: "`asyncio.sleep` yields to the event loop, which changes scheduling; it needs `asyncio` imported"
stability: preview
ported_from: [ruff/ASYNC251]
since: 0.5.0
---

An `async def` does not call `time.sleep`; it awaits `asyncio.sleep`.

**Why:** `time.sleep` blocks the whole event loop.

```snipe
match:
  kind: call
  pattern: time.sleep($T)
  inside: {kind: function_definition, stopBy: {kind: function_definition}, regex: '^async\s'}
  not: {inside: {kind: await}}
message:
  what: "`time.sleep($T)` in an `async def` blocks the whole event loop"
  why: "`time.sleep` halts the thread, so for `$T` seconds no other task on the loop runs, while `asyncio.sleep` hands control back"
  after_fix: "`await asyncio.sleep($T)` waits the same time but lets other tasks run, which changes scheduling; it needs `asyncio` imported"
fix: "await asyncio.sleep($T)"
```

## Examples

### Python

#### Don't

```python
async def poll():
    time.sleep(1)
```

#### Do

```python
async def poll():
    await asyncio.sleep(1)
```
