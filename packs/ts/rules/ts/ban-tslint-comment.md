---
id: ts/ban-tslint-comment
title: "No tslint comments"
languages: [typescript, tsx]
fix: auto
stability: preview
ported_from: [typescript-eslint/ban-tslint-comment]
since: 0.5.0
---

`// tslint:` directives are removed.

**Why:** TSLint is retired; its directives do nothing and mislead.

```snipe
match:
  kind: comment
  regex: '^(//|/\*)\s*tslint:(enable|disable)'
message:
  what: "This comment is a TSLint directive (line $$LINE)"
  why: "TSLint is retired and no longer runs, so the directive does nothing and suggests a rule is being controlled when it is not"
  after_fix: "The comment is removed; no tool reads it, so behaviour is the same"
fix:
  - remove
```

## Examples

### TypeScript

#### Don't

```ts
// tslint:disable-next-line
const a = 1;
```

#### Do

```ts
const a = 1;
```

#### Fixed

```ts
const a = 1;
```

### TSX

#### Don't

```tsx
// tslint:disable-next-line
const a = 1;
```

#### Do

```tsx
const a = 1;
```

#### Fixed

```tsx
const a = 1;
```
