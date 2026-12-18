---
id: js/prefer-error-is-error
title: "Error.isError() rather than instanceof Error"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-error-is-error]
since: 0.5.0
---

Whether a value is an error is tested with `Error.isError(value)`, not `value instanceof Error`.

**Why:** `instanceof` fails for an error made in another realm (an iframe, a worker, a `vm` context); `Error.isError` checks the internal slot every error has.

```snipe
match:
  pattern: "$X instanceof Error"
message:
  what: "`$X instanceof Error` is false for an error made in another realm"
  why: "`instanceof` checks this realm's `Error` prototype chain, so an error from an iframe, a worker or a `vm` context fails the test, while `Error.isError` checks the internal slot every error has"
  after_fix: "`Error.isError($X)` answers the same question on the internal slot, so errors from other realms are now recognised; it needs a runtime that has `Error.isError`"
fix: "Error.isError($X)"
```

## Examples

### JavaScript

#### Don't

```js
if (reason instanceof Error) report(reason);
```

#### Do

```js
if (Error.isError(reason)) report(reason);
```


### JSX

#### Don't

```jsx
if (reason instanceof Error) report(reason);
```

#### Do

```jsx
if (Error.isError(reason)) report(reason);
```


### TypeScript

#### Don't

```ts
if (reason instanceof Error) report(reason);
```

#### Do

```ts
if (Error.isError(reason)) report(reason);
```


### TSX

#### Don't

```tsx
if (reason instanceof Error) report(reason);
```

#### Do

```tsx
if (Error.isError(reason)) report(reason);
```
