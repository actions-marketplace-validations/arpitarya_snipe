---
id: ts/no-non-null-asserted-optional-chain
title: "No non-null assertion after an optional chain"
languages: [typescript, tsx]
fix: suggest
fix_reason: "removing `!` widens the type to include `undefined`, which later code may not handle"
stability: preview
ported_from: [typescript-eslint/no-non-null-asserted-optional-chain]
since: 0.1.0
---

An optional chain (`a?.b`) is not followed by a non-null assertion (`!`).

**Why:** The two contradict each other: `?.` allows `undefined`, and `!` asserts it never happens.

```snipe
match:
  pattern: $X!
  has:
    stopBy: neighbor
    any: [{ kind: member_expression }, { kind: call_expression }, { kind: subscript_expression }]
    has: { kind: optional_chain, stopBy: neighbor }
message:
  what: "`$X` follows `?.` with a `!`"
  why: "The two contradict each other: `?.` allows `undefined` and `!` asserts it never happens, so the compiler is told to ignore the case the code just allowed for"
  after_fix: "The `!` is removed, leaving `$X`; its type now includes `undefined`, which later code may not handle and the compiler will then flag"
fix: "$X"
```

## Examples

### TypeScript

#### Don't

```ts
const name = user?.name!;
```

#### Do

```ts
const name = user?.name;
```

### TSX

#### Don't

```tsx
const name = user?.name!;
```

#### Do

```tsx
const name = user?.name;
```
