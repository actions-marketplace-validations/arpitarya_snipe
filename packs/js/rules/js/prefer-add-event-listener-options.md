---
id: js/prefer-add-event-listener-options
title: "An options object rather than a capture boolean"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-add-event-listener-options]
since: 0.5.0
---

`addEventListener` and `removeEventListener` take `{ capture: true }`, not a bare `true`, as their third argument; a bare `false` is the default and is dropped.

**Why:** A bare boolean doesn't say what it switches on.

```snipe
match:
  any:
    - pattern: "$E.$M($T, $F, true)"
      all: [{ pattern: $ON }]
    - pattern: "$E.$M($T, $F, false)"
      all: [{ pattern: $OFF }]
constraints:
  M: { regex: '^(add|remove)EventListener$' }
message:
  what: "`$E.$M($T, ...)` passes a bare boolean as its third argument"
  why: "A bare boolean does not say that it means `capture`, so the reader must remember the signature to understand it, and `false` is already the default and adds nothing"
  after_fix: "`true` becomes `{ capture: true }` and `false` is dropped; the listener is registered exactly as before"
fix:
  - replace: { target: $ON, with: "$E.$M($T, $F, { capture: true })" }
  - replace: { target: $OFF, with: "$E.$M($T, $F)" }
```

## Examples

### JavaScript

#### Don't

```js
document.addEventListener("click", onClick, true);
```

#### Do

```js
document.addEventListener("click", onClick, { capture: true });
```


### JSX

#### Don't

```jsx
document.addEventListener("click", onClick, true);
```

#### Do

```jsx
document.addEventListener("click", onClick, { capture: true });
```


### TypeScript

#### Don't

```ts
document.addEventListener("click", onClick, true);
```

#### Do

```ts
document.addEventListener("click", onClick, { capture: true });
```


### TSX

#### Don't

```tsx
document.addEventListener("click", onClick, true);
```

#### Do

```tsx
document.addEventListener("click", onClick, { capture: true });
```
