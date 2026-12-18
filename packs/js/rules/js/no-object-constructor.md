---
id: js/no-object-constructor
title: "{} rather than new Object()"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`{}` is equivalent unless `Object` is shadowed; review it"
stability: preview
ported_from: [eslint/no-object-constructor]
since: 0.5.0
---

An empty object is written `{}`, not `Object()` or `new Object()`.

**Why:** The literal is shorter and cannot be redirected by a shadowed `Object`.

```snipe
match:
  any:
    - pattern: new $O()
    - pattern: $O()
constraints:
  O: { kind: identifier, regex: '^Object$' }
where:
  $O: builtin
message:
  what: "`$$MATCH` builds an empty object through the `Object` constructor"
  why: "`Object` can be shadowed by a local name or redirected, so the call may not return a plain object, and the literal `{}` is shorter and cannot be redirected"
  after_fix: "`({})` replaces the call and gives the same empty object; it differs only if `Object` was shadowed in this scope, so confirm it was not"
fix: "({})"
```

## Examples

### JavaScript

#### Don't

```js
const o = new Object();
```

#### Do

```js
const o = {};
```

#### Fixed

```js
const o = ({});
```

### JSX

#### Don't

```jsx
const o = new Object();
```

#### Do

```jsx
const o = {};
```

#### Fixed

```jsx
const o = ({});
```

### TypeScript

#### Don't

```ts
const o = new Object();
```

#### Do

```ts
const o = {};
```

#### Fixed

```ts
const o = ({});
```

### TSX

#### Don't

```tsx
const o = new Object();
```

#### Do

```tsx
const o = {};
```

#### Fixed

```tsx
const o = ({});
```
