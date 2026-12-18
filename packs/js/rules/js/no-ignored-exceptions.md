---
id: js/no-ignored-exceptions
title: "No empty catch"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "what to do with the error is the author's call"
fix_exception: authored
stability: preview
ported_from: [eslint-plugin-sonarjs/no-ignored-exceptions]
since: 0.5.0
---

A `catch` block is not empty (a comment inside counts as handling).

**Why:** An empty `catch` hides failures that someone will later spend hours looking for.

```snipe

match:
  kind: catch_clause
  has: { field: body, regex: '^\{\s*\}$' }
message:
  what: "`$$MATCH` swallows the error with an empty block"
  why: "An empty `catch` hides the failure, so the program carries on in a bad state and someone later spends hours looking for the cause"
  after_fix: "You handle the error by logging it, recovering or rethrowing, or add a comment saying why it is safe to ignore; failures then show up instead of vanishing"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
try {
  save();
} catch (error) {}
```

#### Do

```js
try {
  save();
} catch (error) {
  log(error);
}
```

### JSX

#### Don't

```jsx
try {
  save();
} catch (error) {}
```

#### Do

```jsx
try {
  save();
} catch (error) {
  log(error);
}
```

### TypeScript

#### Don't

```ts
try {
  save();
} catch (error) {}
```

#### Do

```ts
try {
  save();
} catch (error) {
  log(error);
}
```

### TSX

#### Don't

```tsx
try {
  save();
} catch (error) {}
```

#### Do

```tsx
try {
  save();
} catch (error) {
  log(error);
}
```
