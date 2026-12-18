---
id: js/no-case-label-in-switch
title: "No label inside a case"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "whether a case or a label was meant is the author's call"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-sonarjs/no-case-label-in-switch]
since: 0.5.0
---

No labelled statement sits directly in a `case` body.

**Why:** A label like `other:` reads as a mistyped `case other:`.

```snipe

match:
  kind: labeled_statement
  has: { kind: statement_identifier, pattern: $LABEL }
  inside: { any: [{kind: switch_case}, {kind: switch_default}] }
message:
  what: "`$LABEL:` is a label in a `case` body, and it reads like another `case`"
  why: "A label such as `other:` is easily taken for a mistyped `case other:`, so a reader or a later edit may believe it is a branch of the switch when it is not"
  after_fix: "You either delete the label or turn it into the `case` that was meant; the result is either plain statements or a real branch"
```

## How to fix

1. Remove the label, or turn it into the `case` that was meant.

## Examples

### JavaScript

#### Don't

```js
switch (k) {
  case 1:
    other: run();
    break;
}
```

#### Do

```js
switch (k) {
  case 1:
    run();
    break;
}
```

### JSX

#### Don't

```jsx
switch (k) {
  case 1:
    other: run();
    break;
}
```

#### Do

```jsx
switch (k) {
  case 1:
    run();
    break;
}
```

### TypeScript

#### Don't

```ts
switch (k) {
  case 1:
    other: run();
    break;
}
```

#### Do

```ts
switch (k) {
  case 1:
    run();
    break;
}
```

### TSX

#### Don't

```tsx
switch (k) {
  case 1:
    other: run();
    break;
}
```

#### Do

```tsx
switch (k) {
  case 1:
    run();
    break;
}
```
