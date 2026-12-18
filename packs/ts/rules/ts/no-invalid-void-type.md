---
id: ts/no-invalid-void-type
title: "void only as a return type"
languages: [typescript, tsx]
fix: suggest
fix_reason: "`undefined` is what `void` means outside a return type; where the author meant a return type, the diff is wrong"
stability: preview
ported_from: [typescript-eslint/no-invalid-void-type]
since: 0.5.0
---

`void` is used only as a return type or a generic argument, not as a variable, parameter or union member type.

**Why:** Elsewhere `void` is confusing: it means "ignored", not `undefined`.

```snipe
match:
  kind: predefined_type
  regex: '^void$'
  any:
    - inside: { kind: union_type }
    - inside: { kind: type_annotation, inside: { any: [{kind: variable_declarator}, {kind: required_parameter}, {kind: optional_parameter}, {kind: public_field_definition}, {kind: property_signature}] } }
message:
  what: "`$$MATCH` is used outside a return type"
  why: "Outside a return type `void` is confusing: it means \"ignored\", not `undefined`, so a value of this type can hold anything a function returned"
  after_fix: "It becomes `undefined`, which is what was usually meant; if this was really a return type, the change is wrong and should be dropped"
fix: "undefined"
```

## Examples

### TypeScript

#### Don't

```ts
let result: string | void;
```

#### Do

```ts
let result: string | undefined;
```

### TSX

#### Don't

```tsx
let result: string | void;
```

#### Do

```tsx
let result: string | undefined;
```
