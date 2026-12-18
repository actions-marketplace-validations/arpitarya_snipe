---
id: ts/no-extra-non-null-assertion
title: "No repeated non-null assertions"
languages: [typescript, tsx]
fix: auto
stability: preview
ported_from: [typescript-eslint/no-extra-non-null-assertion]
since: 0.1.0
---

A non-null assertion `!` is not repeated.

**Why:** `x!!` means the same as `x!`; the second `!` is a typo.

```snipe
match:
  pattern: $X!!
message:
  what: "`$X!!` asserts non-null twice"
  why: "`x!!` means the same as `x!`, so the second `!` does nothing and is most likely a typo"
  after_fix: "It becomes `$X!`; the assertion and the behaviour are the same"
fix: "$X!"
```

## Examples

### TypeScript

#### Don't

```ts
const n = value!!;
```

#### Do

```ts
const n = value!;
```

### TSX

#### Don't

```tsx
const n = value!!;
```

#### Do

```tsx
const n = value!;
```
