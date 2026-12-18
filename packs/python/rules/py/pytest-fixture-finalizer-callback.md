---
id: py/pytest-fixture-finalizer-callback
title: "A fixture tears down after yield, not with addfinalizer"
languages: [python]
fix: manual
fix_reason: "the fixture's body is rewritten around a `yield`"
fix_exception: restructure
stability: preview
ported_from: [ruff/PT021]
since: 0.5.0
---

A fixture cleans up after `yield`, not by registering a callback with `request.addfinalizer`.

**Why:** A yield fixture reads in order — set up, hand over, tear down — and its cleanup runs only if the setup succeeded.

```snipe
match:
  kind: call
  has: {field: function, regex: '^request\.addfinalizer$'}
  inside:
    kind: function_definition
    stopBy: end
    inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@pytest\.fixture\b'}}
message:
  what: "`$$MATCH` registers the fixture's teardown as a callback and not after a `yield`"
  why: "A callback splits the teardown from the setup, so the fixture does not read in order; a `yield` fixture sets up, hands over and tears down in one place, and runs its cleanup only if the setup succeeded"
  after_fix: "The fixture will `yield` the value with the cleanup after it; the teardown still runs after the test, but you rewrite the body and the finalizer callback goes away"
```

## How to fix

1. Replace `return value` with `yield value`, and move the finalizer's body after the `yield`.

## Examples

### Python

#### Don't

```python
@pytest.fixture
def db(request):
    conn = connect()
    request.addfinalizer(conn.close)
    return conn
```

#### Do

```python
@pytest.fixture
def db():
    conn = connect()
    yield conn
    conn.close()
```
