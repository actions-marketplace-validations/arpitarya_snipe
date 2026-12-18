---
id: js/no-new-wrappers
title: "No primitive wrapper objects"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "dropping `new` changes the value from an object to a primitive, which the author confirms"
stability: preview
ported_from: [eslint/no-new-wrappers, eslint-plugin-sonarjs/no-primitive-wrappers]
since: 0.5.0
---

`String`, `Number` and `Boolean` are not called with `new`.

**Why:** `new Boolean(false)` is an object, so it is truthy; wrapper objects behave unlike their primitives everywhere.

```snipe
match:
  pattern: new $W($$$A)
constraints:
  W: { kind: identifier, regex: '^(String|Number|Boolean)$' }
where:
  $W: builtin
message:
  what: "`new $W(...)` creates a wrapper object instead of a primitive"
  why: "A wrapper is an object, so `new Boolean(false)` is truthy and `new String(\"a\") === \"a\"` is false; conditions and comparisons then give wrong results"
  after_fix: "`$W(...)` returns the primitive, so `===` and truthiness behave like the plain value; check code that relied on it being an object (properties, `instanceof`)"
fix: "$W($$$A)"
```

## Examples

### JavaScript

#### Don't

```js
const ok = new Boolean(flag);
```

#### Do

```js
const ok = Boolean(flag);
```

### JSX

#### Don't

```jsx
const ok = new Boolean(flag);
```

#### Do

```jsx
const ok = Boolean(flag);
```

### TypeScript

#### Don't

```ts
const ok = new Boolean(flag);
```

#### Do

```ts
const ok = Boolean(flag);
```

### TSX

#### Don't

```tsx
const ok = new Boolean(flag);
```

#### Do

```tsx
const ok = Boolean(flag);
```
