---
id: js/no-invalid-remove-event-listener
title: "removeEventListener takes a reference"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the listener must be stored where it was added, in other code"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-unicorn/no-invalid-remove-event-listener]
since: 0.5.0
---

The listener passed to `removeEventListener` is not a new function (an inline function or a `.bind()` call).

**Why:** A new function is never the one that was added, so the call removes nothing and the listener stays.

```snipe
match:
  kind: call_expression
  has:
    field: function
    kind: member_expression
    has:
      field: property
      regex: ^removeEventListener$
  all:
  - has: { field: arguments, has: { nthChild: 1, pattern: $EV } }
  - has:
      field: arguments
      has:
        nthChild: 2
        any:
        - kind: arrow_function
        - kind: function_expression
        - kind: call_expression
          regex: \.bind\(
message:
  what: "`removeEventListener` for `$EV` is given a new function instead of the one that was added"
  why: "An inline function or `.bind()` result is a new function every time, never the one that was added, so the call removes nothing and the listener stays active"
  after_fix: "You keep the listener in a variable, add it and remove that same variable; the listener is then removed, and the variable must be reachable where it was added"
```

## How to fix

1. Keep the listener in a variable, add that, and remove the same variable.

## Examples

### JavaScript

#### Don't

```js
button.removeEventListener("click", () => close());
```

#### Do

```js
button.removeEventListener("click", onClick);
```

### JSX

#### Don't

```jsx
button.removeEventListener("click", () => close());
```

#### Do

```jsx
button.removeEventListener("click", onClick);
```

### TypeScript

#### Don't

```ts
button.removeEventListener("click", () => close());
```

#### Do

```ts
button.removeEventListener("click", onClick);
```

### TSX

#### Don't

```tsx
button.removeEventListener("click", () => close());
```

#### Do

```tsx
button.removeEventListener("click", onClick);
```
