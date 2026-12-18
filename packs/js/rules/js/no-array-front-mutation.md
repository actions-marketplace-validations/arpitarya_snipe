---
id: js/no-array-front-mutation
title: "No unshift() or shift()"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "switching ends changes the order the rest of the code reads"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-unicorn/no-array-front-mutation]
since: 0.5.0
---

Elements are not added to the front of an array with `unshift`.

**Why:** Adding to the front shifts every element, so it is O(n), and the order logic is easy to get backwards.

```snipe

match:
  pattern: $A.unshift($$$X)
message:
  what: "`$A.unshift(…)` adds elements to the front of `$A`"
  why: "Adding to the front shifts every existing element, so each call costs time proportional to the length of `$A`, and code that reads from the front and the back is easy to get backwards"
  after_fix: "You push at the end and read from the end, or build a new array like `[item, ...$A]`; the order of the elements changes unless every reader is switched too, so this needs checking"
```

## How to fix

1. Push at the end and read from the end, or build a new array `[item, ...queue]` where a copy is wanted.

## Examples

### JavaScript

#### Don't

```js
queue.unshift(job);
```

#### Do

```js
queue.push(job);
```

### JSX

#### Don't

```jsx
queue.unshift(job);
```

#### Do

```jsx
queue.push(job);
```

### TypeScript

#### Don't

```ts
queue.unshift(job);
```

#### Do

```ts
queue.push(job);
```

### TSX

#### Don't

```tsx
queue.unshift(job);
```

#### Do

```tsx
queue.push(job);
```
