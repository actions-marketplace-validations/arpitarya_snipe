---
id: js/require-passive-events
title: "Touch and wheel listeners are passive"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "a passive listener can no longer call `preventDefault()`"
stability: preview
ported_from: [eslint-plugin-unicorn/require-passive-events]
since: 0.5.0
---

A `touch*` or `wheel` listener is added with `{ passive: true }`.

**Why:** The browser otherwise waits for the listener before scrolling, which makes the page feel sluggish.

```snipe
match:
  kind: call_expression
  has:
    field: function
    regex: \.addEventListener$
  all:
  - has:
      field: arguments
      has:
        nthChild: 1
        kind: string
        regex: ^.(touchstart|touchmove|touchenter|touchend|touchleave|wheel|mousewheel).$
      not:
        has:
          nthChild: 3
      all:
      - has:
          nthChild: 2
          pattern: $F
message:
  what: "This `touch*` or `wheel` listener is added without `{ passive: true }` (line $$LINE)"
  why: "The browser cannot know the listener will not call `preventDefault()`, so it waits for the listener to finish before it scrolls, and the page feels sluggish"
  after_fix: "Adding `{ passive: true }` lets the browser scroll without waiting; a passive listener can no longer call `preventDefault()`, so one that cancels the scroll stops doing so"
fix:
- insert-after:
    target: $F
    text: ', { passive: true }'
```

## Examples

### JavaScript

#### Don't

```js
el.addEventListener("wheel", onWheel);
```

#### Do

```js
el.addEventListener("wheel", onWheel, { passive: true });
```

### JSX

#### Don't

```jsx
el.addEventListener("wheel", onWheel);
```

#### Do

```jsx
el.addEventListener("wheel", onWheel, { passive: true });
```

### TypeScript

#### Don't

```ts
el.addEventListener("wheel", onWheel);
```

#### Do

```ts
el.addEventListener("wheel", onWheel, { passive: true });
```

### TSX

#### Don't

```tsx
el.addEventListener("wheel", onWheel);
```

#### Do

```tsx
el.addEventListener("wheel", onWheel, { passive: true });
```
