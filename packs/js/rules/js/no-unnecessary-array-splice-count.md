---
id: js/no-unnecessary-array-splice-count
title: "No length as splice count"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/no-unnecessary-array-splice-count]
since: 0.5.0
---

`.splice(i, a.length)` is written `.splice(i)`.

**Why:** Without a count, `splice` removes to the end already.

```snipe
match:
  pattern: "$A.splice($I, $A.length)"
message:
  what: "`$A.splice($I, $A.length)` passes the array's own length as the delete count"
  why: "`splice` already removes everything from the start index to the end when the count is left out, so the length argument only repeats the default and invites a reader to look for a reason"
  after_fix: "`$A.splice($I)` removes the same elements and returns the same array; behaviour is unchanged"
fix: "$A.splice($I)"
```

## Examples

### JavaScript

#### Don't

```js
list.splice(2, list.length);
```

#### Do

```js
list.splice(2);
```

### JSX

#### Don't

```jsx
list.splice(2, list.length);
```

#### Do

```jsx
list.splice(2);
```

### TypeScript

#### Don't

```ts
list.splice(2, list.length);
```

#### Do

```ts
list.splice(2);
```

### TSX

#### Don't

```tsx
list.splice(2, list.length);
```

#### Do

```tsx
list.splice(2);
```
