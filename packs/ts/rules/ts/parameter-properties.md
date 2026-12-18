---
id: ts/parameter-properties
title: "No parameter properties"
languages: [typescript, tsx]
fix: manual
fix_reason: "the property becomes a field in the class body and an assignment in the constructor, placed after any `super()` call; where the field goes among the others is the author's layout"
fix_exception: restructure
stability: preview
ported_from: [typescript-eslint/parameter-properties]
since: 0.5.0
---

Class properties are declared in the class body, not as constructor parameter properties (`constructor(private x: T)`).

**Why:** A parameter property hides a field declaration in the constructor's signature, and is not plain JavaScript.

```snipe
match:
  kind: required_parameter
  has: { kind: accessibility_modifier }
  all:
    - has: { field: pattern, pattern: $N }
  inside: { kind: formal_parameters, inside: { kind: method_definition, has: { field: name, regex: '^constructor$' } } }
message:
  what: "Constructor parameter `$N` also declares a class field"
  why: "A parameter property hides a field declaration in the constructor's signature, and it is not plain JavaScript, so the class's fields cannot be read from its body"
  after_fix: "Declare `$N` in the class body and assign it in the constructor, after any `super()` call; you decide where the field goes among the others"
```

## How to fix

1. Declare the field in the class and assign it in the constructor.

## Examples

### TypeScript

#### Don't

```ts
class Repo {
  constructor(private db: Db) {}
}
```

#### Do

```ts
class Repo {
  private db: Db;
  constructor(db: Db) {
    this.db = db;
  }
}
```

### TSX

#### Don't

```tsx
class Repo {
  constructor(private db: Db) {}
}
```

#### Do

```tsx
class Repo {
  private db: Db;
  constructor(db: Db) {
    this.db = db;
  }
}
```
