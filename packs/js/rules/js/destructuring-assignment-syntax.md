---
id: js/destructuring-assignment-syntax
title: "Destructure two properties read from the same object in a row"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "the two declarations become one; a comment between them, or a getter with side effects in a different order, needs review"
stability: preview
ported_from: [eslint-plugin-sonarjs/destructuring-assignment-syntax]
since: 0.5.0
---

`const a = obj.a; const b = obj.b;` — two consecutive declarations of the same kind, each naming a variable after the property it reads from one object — is `const { a, b } = obj;`. Upstream also groups three or more and array indexes; this rule handles the pair.

**Why:** One destructuring names the source once and the properties together.

```snipe
match:
  kind: lexical_declaration
  any:
    - pattern: "const $A = $O.$A;"
    - pattern: "let $A = $O.$A;"
  precedes:
    all:
      - any:
          - pattern: "const $B = $O.$B;"
          - pattern: "let $B = $O.$B;"
      - pattern: $NEXT
  has: { kind: variable_declarator, pattern: $DECL }
constraints:
  O: { any: [{ kind: identifier }, { kind: this }] }
message:
  what: "`$A` and `$B` are read from `$O` in two consecutive declarations"
  why: "Two lines that each name `$O` and one property say the same thing twice; one destructuring names the source once and lists the properties together"
  after_fix: "The two declarations become `const { $A, $B } = $O;`; the same variables are set, but a comment between them is lost and a getter with side effects on `$O` could run in a different order"
fix:
  - replace: { target: $DECL, with: "{ $A, $B } = $O" }
  - remove: $NEXT
```

## Examples

### JavaScript

#### Don't

```js
const width = size.width;
const height = size.height;
```

#### Do

```js
const { width, height } = size;
```


### JSX

#### Don't

```jsx
const width = size.width;
const height = size.height;
```

#### Do

```jsx
const { width, height } = size;
```


### TypeScript

#### Don't

```ts
const width = size.width;
const height = size.height;
```

#### Do

```ts
const { width, height } = size;
```


### TSX

#### Don't

```tsx
const width = size.width;
const height = size.height;
```

#### Do

```tsx
const { width, height } = size;
```
