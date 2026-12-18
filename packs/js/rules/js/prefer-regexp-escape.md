---
id: js/prefer-regexp-escape
title: "RegExp.escape() rather than a hand-written escape"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-regexp-escape]
since: 0.5.0
---

Text is made safe for a regular expression with `RegExp.escape(text)`, not with a `replace` of the special characters by `\\$&`.

**Why:** The built-in covers every special character and every position; a hand-written class is easy to get subtly wrong.

```snipe
match:
  pattern: "$S.$M($RE, $REP)"
constraints:
  M: { regex: '^(replace|replaceAll)$' }
  RE:
    kind: regex
    regex: '^/\[.*\]/[a-z]*g[a-z]*$'
    all:
      - regex: '\*'
      - regex: '\+'
      - regex: '\?'
      - regex: '\^'
      - regex: '\$'
      - regex: '\{'
      - regex: '\('
      - regex: '\|'
      - regex: '\.'
  REP: { regex: '^["'']\\\\\$&["'']$' }
message:
  what: "`$S.$M` escapes regex special characters with a hand-written character class"
  why: "A hand-written list of special characters is easy to get subtly wrong, such as a missing character or position, which leaves a hole that lets user input change the pattern"
  after_fix: "`RegExp.escape($S)` escapes every special character correctly; the output is equivalent for normal input, but it needs a runtime that has `RegExp.escape`"
fix: "RegExp.escape($S)"
```

## Examples

### JavaScript

#### Don't

```js
const safe = input.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
```

#### Do

```js
const safe = RegExp.escape(input);
```


### JSX

#### Don't

```jsx
const safe = input.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
```

#### Do

```jsx
const safe = RegExp.escape(input);
```


### TypeScript

#### Don't

```ts
const safe = input.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
```

#### Do

```ts
const safe = RegExp.escape(input);
```


### TSX

#### Don't

```tsx
const safe = input.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
```

#### Do

```tsx
const safe = RegExp.escape(input);
```
