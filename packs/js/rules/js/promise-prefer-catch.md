---
id: js/promise-prefer-catch
title: "catch, not a second then argument"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`.catch(b).then(a)` passes the handler's result on to `a` where `.then(a, b)` did not; review the order before accepting"
stability: preview
ported_from: [eslint-plugin-promise/prefer-catch]
since: 0.5.0
---

Rejections are handled with `.catch()`, not with `.then()`'s second argument.

**Why:** A reader looking for error handling looks for `.catch`; the second argument of `.then` is easy to miss.

```snipe
match:
  pattern: $P.then($A, $B)
message:
  what: "This `.then()` passes its rejection handler as a second argument (line $$LINE)"
  why: "A reader looking for error handling looks for `.catch`, so a handler in `.then`'s second argument is easy to miss; it also does not catch an error thrown by the first callback"
  after_fix: "`.catch(handler).then(callback)` makes the error path explicit, but a handled error now flows on into the `.then`, where the original skipped it; check the order before accepting"
fix: "$P.catch($B).then($A)"
```

## Examples

### JavaScript

#### Don't

```js
load().then(show, report);
```

#### Do

```js
load().catch(report).then(show);
```

### JSX

#### Don't

```jsx
load().then(show, report);
```

#### Do

```jsx
load().catch(report).then(show);
```

### TypeScript

#### Don't

```ts
load().then(show, report);
```

#### Do

```ts
load().catch(report).then(show);
```

### TSX

#### Don't

```tsx
load().then(show, report);
```

#### Do

```tsx
load().catch(report).then(show);
```
