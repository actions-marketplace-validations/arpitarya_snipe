---
id: js/public-static-readonly
title: "A public static field is readonly"
languages: [typescript, tsx]
fix: suggest
fix_reason: "code elsewhere may assign the field; the reviewer checks before it becomes readonly"
stability: preview
ported_from: [eslint-plugin-sonarjs/public-static-readonly]
since: 0.5.0
---

A `static` field that is public and has a value is marked `readonly`.

**Why:** A public static field is global state any module can change; `readonly` makes it the constant it usually is.

```snipe
match:
  kind: public_field_definition
  has: { field: value, regex: '(?s).' }
  all:
    - regex: '(^|\s)static\s'
  not:
    any:
      - regex: '\breadonly\b'
      - regex: '^(?:@[^\n]*\s+)*(private|protected)\s'
      - has: { kind: private_property_identifier }
message:
  what: "This public `static` field with a value can be reassigned from any module (line $$LINE)"
  why: "A public static field is global state that any module can change, which makes behaviour depend on who ran last; `readonly` would make it the constant it usually is"
  after_fix: "The field becomes `static readonly`, so TypeScript refuses any assignment to it; the runtime value is unchanged, but code elsewhere that assigns the field will now fail to compile, so check for that first"
fix:
  - edit-text: { pattern: '\bstatic(\s+)', replace: 'static readonly${1}' }
```

## Examples

### TypeScript

#### Don't

```ts
class Config {
  public static retries = 3;
}
```

#### Do

```ts
class Config {
  public static readonly retries = 3;
}
```


### TSX

#### Don't

```tsx
class Config {
  public static retries = 3;
}
```

#### Do

```tsx
class Config {
  public static readonly retries = 3;
}
```
