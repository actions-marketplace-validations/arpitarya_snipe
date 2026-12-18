---
id: js/prefer-destructuring
title: "Destructure a property into a variable of its name"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "a getter on the object runs the same, but a TypeScript annotation on the variable is dropped"
stability: preview
ported_from: [eslint/prefer-destructuring]
since: 0.5.0
---

A `const` declaring one variable from the property of the same name is destructured (`const { name } = user`). Array indexes are left alone in this port.

**Why:** Destructuring names the property once.

```snipe

match:
  kind: lexical_declaration
  any:
    - pattern: "const $X = $O.$X;"
message:
  what: "`const $X = $O.$X` repeats the property name as the variable name"
  why: "The name is written twice and the line reads as a copy, while destructuring names the property once and shows that the variable takes the property's own name"
  after_fix: "`const { $X } = $O;` declares the same variable with the same value; a TypeScript type annotation on the variable is dropped and has to be added back if wanted"
fix: "const { $X } = $O;"
```

## Examples

### JavaScript

#### Don't

```js
const name = user.name;
```

#### Do

```js
const { name } = user;
```

### JSX

#### Don't

```jsx
const name = user.name;
```

#### Do

```jsx
const { name } = user;
```

### TypeScript

#### Don't

```ts
const name = user.name;
```

#### Do

```ts
const { name } = user;
```

### TSX

#### Don't

```tsx
const name = user.name;
```

#### Do

```tsx
const { name } = user;
```
