---
id: ts/consistent-type-assertions
title: "as, not angle-bracket assertions"
languages: [typescript]
fix: auto
stability: preview
ported_from: [typescript-eslint/consistent-type-assertions]
since: 0.5.0
---

A type assertion is written `x as T`, not `<T>x`.

**Why:** The angle-bracket form cannot be used in TSX and reads like a generic.

```snipe
match:
  kind: type_assertion
  all:
  - has:
      kind: type_arguments
      has: {pattern: $T}
  - has:
      not: {kind: type_arguments}
      pattern: $E
      regex: .
message:
  what: "`<$T>` asserts a type with angle brackets"
  why: "The angle-bracket form cannot be used in TSX files and reads like a generic, so a codebase using both has two spellings for one thing"
  after_fix: "It becomes `($E as $T)`; the assertion is the same, only written the other way"
fix: ($E as $T)
```

## Examples

### TypeScript

#### Don't

```ts
const n = <number>value;
```

#### Do

```ts
const n = (value as number);
```

#### Fixed

```ts
const n = (value as number);
```
