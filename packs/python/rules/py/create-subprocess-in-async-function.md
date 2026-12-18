---
id: py/create-subprocess-in-async-function
title: "No blocking subprocess creation in an async function"
languages: [python]
fix: manual
fix_reason: "the call is replaced by `asyncio.create_subprocess_exec`, which the code around it awaits"
fix_exception: restructure
stability: preview
ported_from: [ruff/ASYNC220]
since: 0.5.0
---

An `async def` does not call `subprocess.Popen` or `os.popen`: it blocks the event loop until it returns. A call in a nested `def` or `lambda` is not reported.

**Why:** While the call blocks, no other task on the loop runs.

```snipe
match:
  kind: call
  has: {field: function, pattern: $F, regex: '^(subprocess\.Popen|os\.popen)$'}
  inside: {kind: function_definition, regex: '^async\s', stopBy: {any: [{kind: function_definition}, {kind: lambda}]}}

message:
  what: "`$F` blocks the event loop inside an `async def`"
  why: "While the call blocks, no other task on the loop runs, so every other coroutine stalls until the process is created"
  after_fix: "`asyncio.create_subprocess_exec`, or `await asyncio.to_thread(...)` around the call, keeps the loop running; the code around it must await the new call, and the returned object type differs"
```

## How to fix

1. Use `asyncio.create_subprocess_exec`, or run the blocking call in a thread with `await asyncio.to_thread(...)`.

## Examples

### Python

#### Don't

```python
async def start(cmd):
    return subprocess.Popen(cmd)
```

#### Do

```python
async def start(cmd):
    return await asyncio.create_subprocess_exec(*cmd)
```
