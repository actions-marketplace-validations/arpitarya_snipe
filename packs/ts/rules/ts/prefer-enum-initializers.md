---
id: ts/prefer-enum-initializers
title: "Enum members have initialisers"
languages: [typescript, tsx]
fix: suggest
fix_reason: "the suggested value fixes today's order; review it before relying on it"
stability: preview
ported_from: [typescript-eslint/prefer-enum-initializers]
since: 0.5.0
---

Each enum member is given its value explicitly.

**Why:** Implicit values change when members are reordered or inserted, which silently changes stored data.

```snipe
match:
  kind: property_identifier
  inside: { kind: enum_body }
  pattern: $M
message:
  what: "Enum member `$M` has no explicit value"
  why: "Implicit values change when members are reordered or inserted, which silently changes data that was stored or sent with the old numbers"
  after_fix: "It becomes `$M = '$M'`, a string value; this fixes today's order into a value, so check it before relying on it, as a number may have been meant"
fix: "$M = '$M'"
```

## Examples

### TypeScript

#### Don't

```ts
enum Status {
  Open,
}
```

#### Do

```ts
enum Status {
  Open = 'Open',
}
```

### TSX

#### Don't

```tsx
enum Status {
  Open,
}
```

#### Do

```tsx
enum Status {
  Open = 'Open',
}
```
