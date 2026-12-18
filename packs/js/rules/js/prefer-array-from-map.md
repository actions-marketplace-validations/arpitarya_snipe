---
id: js/prefer-array-from-map
title: "Array.from(x, f) rather than Array.from(x).map(f)"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "the mapper receives `(value, index)` but not the array as its third argument"
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-array-from-map]
since: 0.5.0
---

`Array.from(x).map(f)` is written `Array.from(x, f)`.

**Why:** One array instead of two.

```snipe
match:
  pattern: "Array.from($X).map($F)"
message:
  what: "`Array.from($X).map(...)` builds an intermediate array only to map it"
  why: "`Array.from` creates a full array and `map` immediately creates a second one, so the first is allocated and thrown away"
  after_fix: "The mapper moves into `Array.from($X, ...)`, which builds one array; the mapper still gets `(value, index)` but no longer gets the array as a third argument, so a callback that uses that argument needs review"
fix: "Array.from($X, $F)"
```

## Examples

### JavaScript

#### Don't

```js
const ids = Array.from(nodes).map((n) => n.id);
```

#### Do

```js
const ids = Array.from(nodes, (n) => n.id);
```

### JSX

#### Don't

```jsx
const ids = Array.from(nodes).map((n) => n.id);
```

#### Do

```jsx
const ids = Array.from(nodes, (n) => n.id);
```

### TypeScript

#### Don't

```ts
const ids = Array.from(nodes).map((n) => n.id);
```

#### Do

```ts
const ids = Array.from(nodes, (n) => n.id);
```

### TSX

#### Don't

```tsx
const ids = Array.from(nodes).map((n) => n.id);
```

#### Do

```tsx
const ids = Array.from(nodes, (n) => n.id);
```
