---
id: js/no-unnecessary-array-flat-depth
title: "No flat(1)"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/no-unnecessary-array-flat-depth]
since: 0.5.0
---

`.flat(1)` is written `.flat()`.

**Why:** 1 is the default depth.

```snipe
match:
  pattern: "$A.flat(1)"
message:
  what: "`$A.flat(1)` passes the default depth"
  why: "`1` is already the default depth of `flat`, so the argument adds noise and suggests a non-default choice was made"
  after_fix: "`$A.flat()` replaces it with the same result"
fix: "$A.flat()"
```

## Examples

### JavaScript

#### Don't

```js
const list = rows.flat(1);
```

#### Do

```js
const list = rows.flat();
```

### JSX

#### Don't

```jsx
const list = rows.flat(1);
```

#### Do

```jsx
const list = rows.flat();
```

### TypeScript

#### Don't

```ts
const list = rows.flat(1);
```

#### Do

```ts
const list = rows.flat();
```

### TSX

#### Don't

```tsx
const list = rows.flat(1);
```

#### Do

```tsx
const list = rows.flat();
```
