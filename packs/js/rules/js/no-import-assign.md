---
id: js/no-import-assign
title: "An imported binding is not reassigned"
languages: [javascript, jsx]
fix: manual
fix_reason: "the new value needs a variable of its own"
fix_exception: value
stability: preview
ported_from: [eslint/no-import-assign]
since: 0.1.0
---

Code doesn't assign a new value to a name bound by `import`.

**Why:** Imported bindings are read-only: assigning to one throws a TypeError.

```snipe
match:
  kind: identifier
where:
  $$MATCH: [write, { binding: import }]
message:
  what: "`$$MATCH` is an imported binding and is assigned a new value"
  why: "Imported bindings are read-only, so the assignment throws a TypeError when it runs"
  after_fix: "A local variable copied from the import takes the new value and the import stays untouched; the assignment no longer throws, and only the local copy changes"
```

## How to fix

1. Copy the import into a local variable and change that.

## Examples

### JavaScript

#### Don't

```js
import config from "./config.js";
config = {};
```

#### Do

```js
import config from "./config.js";
const local = { ...config };
```

### JSX

#### Don't

```jsx
import config from "./config.js";
config = {};
```

#### Do

```jsx
import config from "./config.js";
const local = { ...config };
```
