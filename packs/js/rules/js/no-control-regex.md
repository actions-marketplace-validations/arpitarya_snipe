---
id: js/no-control-regex
title: "No control characters in regular expressions"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "which character was meant needs the author"
fix_exception: value
stability: preview
ported_from: [eslint/no-control-regex, eslint-plugin-regexp/no-control-character]
since: 0.1.0
---

A regular expression literal doesn't match ASCII control characters (`\x00`–`\x1F`).

**Why:** Control characters rarely appear in text, so matching them is usually an escaping mistake.

```snipe
match:
  kind: regex_pattern
  regex: \\x[01][0-9a-fA-F]|\\u00[01][0-9a-fA-F]|[\x00-\x1f]
message:
  what: "The pattern `$$MATCH` matches an ASCII control character (`\\x00` to `\\x1F`)"
  why: "Control characters almost never occur in real text, so matching one is usually an escaping mistake that makes the expression fail to match what it was meant to"
  after_fix: "You use the named escape (`\\t`, `\\n`, `\\f`) if that was meant, or remove the control character; the pattern then matches the intended text instead"
```

## How to fix

1. Use the named escape (`\t`, `\n`, `\f`) if one was meant.
2. Otherwise remove the control character from the pattern.

## Examples

### JavaScript

#### Don't

```js
const re = /\x0C/;
```

#### Do

```js
const re = /\f/;
```

### JSX

#### Don't

```jsx
const re = /\x0C/;
```

#### Do

```jsx
const re = /\f/;
```

### TypeScript

#### Don't

```ts
const re = /\x0C/;
```

#### Do

```ts
const re = /\f/;
```

### TSX

#### Don't

```tsx
const re = /\x0C/;
```

#### Do

```tsx
const re = /\f/;
```
