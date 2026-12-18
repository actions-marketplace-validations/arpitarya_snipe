---
id: js/escape-case
title: "Upper-case hex digits in escapes"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/escape-case]
since: 0.5.0
---

Hexadecimal digits in `\x`, `\u` and `\u{…}` escapes are upper case.

**Why:** Mixed case makes the same character look like two; one case is easier to search for.

```snipe

match:
  kind: escape_sequence
  pattern: $E
  regex: '^\\(x[0-9A-Fa-f]*[a-f][0-9A-Fa-f]*|u[0-9A-Fa-f]*[a-f][0-9A-Fa-f]*|u\{[0-9A-Fa-f]*[a-f][0-9A-Fa-f]*\})$'
transform:
  P: { substring: { source: $E, endChar: 2 } }
  D: { substring: { source: $E, startChar: 2 } }
message:
  what: "The escape `$$MATCH` writes its hex digits in lower case"
  why: "The same character can be spelled two ways (`\\u00a0` and `\\u00A0`), so a search for one spelling misses the other and the code reads as inconsistent"
  after_fix: "Upper-cases the hex digits; the escape still names the same character, so this is layout only"
fix: "$P$D|upper"
```

## How to fix

1. Upper-case the letters a–f in the escape (`\u00a0` → `\u00A0`).

## Examples

### JavaScript

#### Don't

```js
const nbsp = "\u00a0";
```

#### Do

```js
const nbsp = "\u00A0";
```

### JSX

#### Don't

```jsx
const nbsp = "\u00a0";
```

#### Do

```jsx
const nbsp = "\u00A0";
```

### TypeScript

#### Don't

```ts
const nbsp = "\u00a0";
```

#### Do

```ts
const nbsp = "\u00A0";
```

### TSX

#### Don't

```tsx
const nbsp = "\u00a0";
```

#### Do

```tsx
const nbsp = "\u00A0";
```
