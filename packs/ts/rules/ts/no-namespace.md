---
id: ts/no-namespace
title: "No TypeScript namespaces"
languages: [typescript, tsx]
fix: manual
fix_reason: "moving a namespace's members into a module changes every import"
fix_exception: restructure
stability: preview
ported_from: [typescript-eslint/no-namespace]
since: 0.1.0
---

Code is organised with ES modules, not `namespace` or `module` blocks; `declare module "x"` and
`declare global` are allowed.

**Why:** Namespaces predate ES modules and don't work with modern bundlers and tooling as well.

```snipe
match:
  any:
    - kind: internal_module
      has: { field: name, pattern: $N }
    - kind: module
      has: { field: name, kind: identifier, pattern: $N }
  not:
    inside: { kind: ambient_declaration, stopBy: end }
message:
  what: "`$N` is a TypeScript `namespace` or `module` block"
  why: "Namespaces predate ES modules and do not work as well with modern bundlers and tooling, which cannot always erase or tree-shake them"
  after_fix: "Move the members of `$N` to a module of their own, export them and import them where the namespace was used; every importer changes"
```

## How to fix

1. Move the namespace's members to a module of their own.
2. Export them, and import them where the namespace was used.

## Examples

### TypeScript

#### Don't

```ts
namespace Geometry {
  export const pi = 3.14;
}
```

#### Do

```ts
export const pi = 3.14;
```

### TSX

#### Don't

```tsx
namespace Geometry {
  export const pi = 3.14;
}
```

#### Do

```tsx
export const pi = 3.14;
```
