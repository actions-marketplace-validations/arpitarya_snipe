---
id: py/blocking-input-in-async-function
title: "No input() in an async function"
languages: [python]
fix: manual
fix_reason: "the call is replaced by a read from the terminal in a thread (`await asyncio.to_thread(input, ...)`), which the code around it awaits"
fix_exception: restructure
stability: preview
ported_from: [ruff/ASYNC250]
since: 0.5.0
---

An `async def` does not call `input()`: it blocks the event loop until it returns. A call in a nested `def` or `lambda` is not reported.

**Why:** While the call blocks, no other task on the loop runs.

```snipe
match:
  kind: call
  has: {field: function, regex: '^input$'}
  inside: {kind: function_definition, regex: '^async\s', stopBy: {any: [{kind: function_definition}, {kind: lambda}]}}

message:
  what: "`input()` in an `async def` stops the event loop (line $$LINE)"
  why: "While `input()` waits for the user, no other task on the loop runs, so the whole program freezes"
  after_fix: "You read in a thread with `await asyncio.to_thread(input, ...)`; the function awaits the line and other tasks keep running while it waits"
```

## How to fix

1. Use a read from the terminal in a thread (`await asyncio.to_thread(input, ...)`), or run the blocking call in a thread with `await asyncio.to_thread(...)`.

## Examples

### Python

#### Don't

```python
async def ask():
    return input("name? ")
```

#### Do

```python
async def ask():
    return await asyncio.to_thread(input, "name? ")
```
