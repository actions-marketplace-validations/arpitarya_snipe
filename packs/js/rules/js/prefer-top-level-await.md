---
id: js/prefer-top-level-await
title: "Top-level await rather than an async IIFE"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the file must be a module, and a rejection now fails the import"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-top-level-await]
since: 0.5.0
---

A module does not wrap its top-level code in an async immediately-invoked function.

**Why:** Top-level `await` runs the same code without the wrapper, and a rejection is not lost.

```snipe

match:
  kind: expression_statement
  inside: { kind: program }
  has: { kind: call_expression, has: { field: function, kind: parenthesized_expression, has: { kind: arrow_function, regex: '^async\b' } } }
message:
  what: "The top-level code is wrapped in an async function that is called at once (line $$LINE)"
  why: "The wrapper only exists to allow `await`, and a rejection inside it is easy to lose, since nothing waits for the promise the wrapper returns"
  after_fix: "You remove the wrapper and use `await` at the top of the module; the file must be an ES module, and a rejection now fails the import instead of being lost"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
(async () => {
  await start();
})();
```

#### Do

```js
await start();
```

### JSX

#### Don't

```jsx
(async () => {
  await start();
})();
```

#### Do

```jsx
await start();
```

### TypeScript

#### Don't

```ts
(async () => {
  await start();
})();
```

#### Do

```ts
await start();
```

### TSX

#### Don't

```tsx
(async () => {
  await start();
})();
```

#### Do

```tsx
await start();
```
