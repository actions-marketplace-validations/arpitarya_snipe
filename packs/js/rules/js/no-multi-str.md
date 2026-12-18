---
id: js/no-multi-str
title: "No multiline strings with a backslash"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint/no-multi-str]
since: 0.5.0
---

A string is not continued onto the next line with a trailing backslash.

**Why:** The backslash-newline is easy to break with trailing whitespace; a template literal or `+` says the same clearly.

```snipe
match:
  kind: string
  regex: '\\\r?\n'
message:
  what: "A string literal is continued onto the next line with a trailing backslash (line $$LINE)"
  why: "The backslash-newline breaks silently if trailing whitespace follows the backslash, and it hides where the string ends; a template literal or `+` says the same clearly"
  after_fix: "The backslash and newline are removed, joining the parts into one string; check for the leading whitespace of the next line, which stays in the string"
fix:
  - edit-text: { pattern: '\\\r?\n', replace: '' }
```

## How to fix

1. Use a template literal, or join the parts with `+`.

## Examples

### JavaScript

#### Don't

```js
const s = 'one \
two';
```

#### Do

```js
const s = 'one two';
```

### JSX

#### Don't

```jsx
const s = 'one \
two';
```

#### Do

```jsx
const s = 'one two';
```

### TypeScript

#### Don't

```ts
const s = 'one \
two';
```

#### Do

```ts
const s = 'one two';
```

### TSX

#### Don't

```tsx
const s = 'one \
two';
```

#### Do

```tsx
const s = 'one two';
```
