---
id: js/consistent-assert
title: "Call assert.ok rather than assert"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/consistent-assert]
since: 0.5.0
---

The `assert` module is called through its methods (`assert.ok(…)`), not as a function.

**Why:** `assert.ok` names the check; the bare call reads the same but hides which assertion it is.

```snipe

match:
  kind: call_expression
  has: { field: function, kind: identifier, regex: '^assert$', pattern: $F }
where:
  $F: { imported-from: [assert, "node:assert", "assert/strict", "node:assert/strict"] }
message:
  what: "`$F(...)` calls the `assert` module as a bare function"
  why: "A bare `assert(x)` checks the same thing as `assert.ok(x)` but hides which assertion it is, so the code reads less clearly than its siblings that name their method"
  after_fix: "The call becomes `assert.ok(...)`; it does the same check with the same message, so behaviour is unchanged"
fix:
  - replace: { target: $F, with: "assert.ok" }
```

## Examples

### JavaScript

#### Don't

```js
import assert from "node:assert";
assert(ready);
```

#### Do

```js
import assert from "node:assert";
assert.ok(ready);
```

### JSX

#### Don't

```jsx
import assert from "node:assert";
assert(ready);
```

#### Do

```jsx
import assert from "node:assert";
assert.ok(ready);
```

### TypeScript

#### Don't

```ts
import assert from "node:assert";
assert(ready);
```

#### Do

```ts
import assert from "node:assert";
assert.ok(ready);
```

### TSX

#### Don't

```tsx
import assert from "node:assert";
assert(ready);
```

#### Do

```tsx
import assert from "node:assert";
assert.ok(ready);
```
