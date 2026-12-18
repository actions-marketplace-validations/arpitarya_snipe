---
id: ts/adjacent-overload-signatures
title: "Overloads of one name sit together"
languages: [typescript, tsx]
fix: suggest
fix_reason: "each overload moves up below the one before it, keeping their order; a comment above it stays where it was"
stability: preview
ported_from: [typescript-eslint/adjacent-overload-signatures]
since: 0.5.0
---

The overload signatures of one function or method are written one after another, with no other member between them.

**Why:** Overloads read as one declaration; one split from the others is easy to miss when the function changes.

```snipe
utils:
  member:
    any:
      - kind: method_signature
      - kind: abstract_method_signature
      - kind: method_definition
        not: { regex: '^(?:(?:public|protected|private|static|override|async)\s+)*[gs]et\s' }
      - kind: function_signature
      - kind: function_declaration
match:
  matches: member
  all:
    - has: { field: name, pattern: $N }
    - follows:
        stopBy: end
        matches: member
        has: { field: name, pattern: $N }
        pattern: $PREV
    - not:
        follows:
          stopBy: { not: { any: [{ regex: '^[;,]$' }, { kind: comment }] } }
          matches: member
          has: { field: name, pattern: $N }
message:
  what: "The overloads of `$N` are split up by another member"
  why: "Overloads read as one declaration; a signature separated from the others is easy to miss, so a change to the function can leave one overload out of date"
  after_fix: "This signature moves up below the previous overload of `$N`, in the same order; a comment above it stays where it was, and behaviour is unchanged"
fix:
  - move: { after: $PREV }
```

## How to fix

1. Move this signature up so that every overload of the name is together, before the implementation.

## Examples

### TypeScript

#### Don't

```ts
class Store {
  get(id: string): Item;
  clear(): void;
  get(ids: string[]): Item[];
  get(x: string | string[]) { return lookup(x); }
}
```

#### Do

```ts
class Store {
  get(id: string): Item;
  get(ids: string[]): Item[];
  get(x: string | string[]) { return lookup(x); }
  clear(): void;
}
```

### TSX

#### Don't

```tsx
class Store {
  get(id: string): Item;
  clear(): void;
  get(ids: string[]): Item[];
  get(x: string | string[]) { return lookup(x); }
}
```

#### Do

```tsx
class Store {
  get(id: string): Item;
  get(ids: string[]): Item[];
  get(x: string | string[]) { return lookup(x); }
  clear(): void;
}
```
