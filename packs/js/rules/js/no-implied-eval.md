---
id: js/no-implied-eval
title: "No string code in setTimeout"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "turning the string into a function means writing that code"
fix_exception: authored
stability: preview
ported_from: [eslint/no-implied-eval]
since: 0.5.0
---

`setTimeout`, `setInterval` and `execScript` are not given code as a string.

**Why:** The string is evaluated like `eval`: slow, invisible to tools, and an injection risk.

```snipe
match:
  kind: call_expression
  has:
    field: function
    regex: ^(window\.|globalThis\.|self\.)?(setTimeout|setInterval|execScript)$
    pattern: $F
  all:
  - has:
      field: arguments
      has:
        nthChild: 1
        any:
        - kind: string
        - kind: template_string
        - kind: binary_expression
          has:
            kind: string
message:
  what: "`$F` is given code as a string"
  why: "The string is evaluated like `eval`, which is slow, invisible to tools and linters, and an injection risk if any part of it is attacker-influenced"
  after_fix: "You pass a function such as `() => refresh()`, so the code is checked by tools and runs in its own scope; you write that function, since the string must be turned into code"
```

## How to fix

1. Pass a function: `setTimeout(() => refresh(), 1000)`.

## Examples

### JavaScript

#### Don't

```js
setTimeout("refresh()", 1000);
```

#### Do

```js
setTimeout(refresh, 1000);
```

### JSX

#### Don't

```jsx
setTimeout("refresh()", 1000);
```

#### Do

```jsx
setTimeout(refresh, 1000);
```

### TypeScript

#### Don't

```ts
setTimeout("refresh()", 1000);
```

#### Do

```ts
setTimeout(refresh, 1000);
```

### TSX

#### Don't

```tsx
setTimeout("refresh()", 1000);
```

#### Do

```tsx
setTimeout(refresh, 1000);
```
