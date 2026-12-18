---
id: ts/consistent-generic-constructors
title: "Type arguments on the constructor, not the annotation"
languages: [typescript, tsx]
fix: auto
stability: preview
ported_from: [typescript-eslint/consistent-generic-constructors]
since: 0.5.0
---

`const m = new Map<K, V>()` is written instead of `const m: Map<K, V> = new Map()`.

**Why:** Writing the type once, on the constructor, avoids repeating the name and lets the variable's type be inferred.

```snipe
match:
  kind: variable_declarator
  all:
  - has: {field: name, pattern: $N}
  - has:
      field: type
      has:
        kind: generic_type
        pattern: $G
        all:
        - has: {field: name, pattern: $C}
        - has: {field: type_arguments, pattern: $A}
  - has:
      field: value
      kind: new_expression
      all:
      - has: {field: constructor, pattern: $C}
      - not:
          has: {field: type_arguments, regex: .}
      - has: {field: arguments, pattern: $ARGS}
message:
  what: "`$N` repeats `$C` in its annotation and again on the constructor"
  why: "The type name is written twice, so the two can drift apart, and the variable's type could simply be inferred from the constructor"
  after_fix: "The annotation goes and `new $C$A` carries the type arguments; the inferred type is the same, so behaviour does not change"
fix: $N = new $C$A$ARGS
```

## Examples

### TypeScript

#### Don't

```ts
const seen: Set<string> = new Set();
```

#### Do

```ts
const seen = new Set<string>();
```

#### Fixed

```ts
const seen = new Set<string>();
```

### TSX

#### Don't

```tsx
const seen: Set<string> = new Set();
```

#### Do

```tsx
const seen = new Set<string>();
```

#### Fixed

```tsx
const seen = new Set<string>();
```
