---
id: ts/no-misused-new
title: "No constructors declared in interfaces, and no `new` methods in classes"
languages: [typescript, tsx]
fix: manual
fix_reason: "the intended constructor signature needs the author"
fix_exception: value
stability: preview
ported_from: [typescript-eslint/no-misused-new]
since: 0.1.0
---

An interface doesn't declare a method named `constructor`, and a class doesn't declare a method
named `new`.

**Why:** Both look like constructors but are ordinary methods; constructors in types are written
`new (): T`.

```snipe
match:
  any:
    - kind: method_signature
      has: { field: name, regex: ^constructor$, pattern: $N }
      inside: { kind: interface_body, stopBy: neighbor }
    - kind: method_definition
      has: { field: name, regex: ^new$, pattern: $N }
message:
  what: "`$N` is a plain method named like a constructor"
  why: "A method named `constructor` in an interface or `new` in a class looks like a constructor but is an ordinary method, so `new` on the type does not behave as it seems to promise"
  after_fix: "Describe a constructor with `new (…): T` in an interface, or `constructor(…)` in a class; you write the signature, and it then really is a constructor"
```

## How to fix

1. In an interface, describe a constructor with `new (…): T`.
2. In a class, use `constructor(…)`.

## Examples

### TypeScript

#### Don't

```ts
interface Point {
  constructor(): void;
}
```

#### Do

```ts
interface PointConstructor {
  new (): object;
}
```

### TSX

#### Don't

```tsx
interface Point {
  constructor(): void;
}
```

#### Do

```tsx
interface PointConstructor {
  new (): object;
}
```
