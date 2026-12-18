---
id: js/prefer-add-event-listener
title: "addEventListener rather than an on-property"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the listener can no longer be replaced by a later assignment, which other code may rely on"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-add-event-listener]
since: 0.5.0
---

Event handlers are added with `addEventListener`, not by assigning an `on…` property.

**Why:** An assignment replaces whatever handler was there before; listeners stack.

```snipe
match:
  kind: assignment_expression
  has:
    field: left
    kind: member_expression
    has:
      field: property
      regex: ^on(click|change|input|submit|load|error|keydown|keyup|keypress|mousedown|mouseup|mousemove|mouseover|mouseout|focus|blur|scroll|resize|message|close|open)$
      pattern: $P
  all:
  - has:
      field: right
      not:
        kind: 'null'
message:
  what: "`$P` is assigned as the element's only event handler"
  why: "An `on…` property holds one handler, so assigning it overwrites whatever handler other code set earlier, which then silently stops firing"
  after_fix: "`addEventListener` adds the handler next to any others instead of replacing them; check that nothing relied on the old handler being replaced, and keep the handler function so `removeEventListener` can remove it later"
```

## How to fix

1. Write `el.addEventListener("click", handler)`; to remove it later keep the handler and call `removeEventListener`.

## Examples

### JavaScript

#### Don't

```js
button.onclick = save;
```

#### Do

```js
button.addEventListener("click", save);
```

### JSX

#### Don't

```jsx
button.onclick = save;
```

#### Do

```jsx
button.addEventListener("click", save);
```

### TypeScript

#### Don't

```ts
button.onclick = save;
```

#### Do

```ts
button.addEventListener("click", save);
```

### TSX

#### Don't

```tsx
button.onclick = save;
```

#### Do

```tsx
button.addEventListener("click", save);
```
