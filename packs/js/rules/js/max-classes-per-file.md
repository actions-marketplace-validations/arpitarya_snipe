---
id: js/max-classes-per-file
title: "One class per file"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the class moves to another file and its users import it"
fix_exception: restructure
stability: preview
ported_from: [eslint/max-classes-per-file]
since: 0.5.0
---

A file declares at most one class (the upstream default, `max: 1`). The second and later top-level classes are reported.

**Why:** A file per class keeps each one findable by its file name and its imports explicit.

```snipe

match:
  any: [{kind: class_declaration}, {kind: class}]
  follows: { stopBy: end, any: [{kind: class_declaration}, {kind: export_statement, has: { kind: class_declaration }}, {kind: lexical_declaration, has: { stopBy: end, kind: class }}] }
  inside: { kind: program, stopBy: end }
message:
  what: "This class is the second or later class declared in this file (line $$LINE)"
  why: "One class per file keeps each class findable by its file name and its imports explicit; several in one file hide the extras from search and tooling"
  after_fix: "You move the class to its own file and import it where it is used; behaviour is the same, but every user of the class needs a new import and any private helper it shared must be exported"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
class A {}
class B {}
```

#### Do

```js
class A {}
```

### JSX

#### Don't

```jsx
class A {}
class B {}
```

#### Do

```jsx
class A {}
```

### TypeScript

#### Don't

```ts
class A {}
class B {}
```

#### Do

```ts
class A {}
```

### TSX

#### Don't

```tsx
class A {}
class B {}
```

#### Do

```tsx
class A {}
```
