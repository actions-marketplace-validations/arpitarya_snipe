---
id: js/text-encoding-identifier-case
title: "Write the encoding as \"utf8\""
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "an API outside Node (such as `TextDecoder` in old engines) may expect the hyphenated name"
stability: preview
ported_from: [eslint-plugin-unicorn/text-encoding-identifier-case]
since: 0.5.0
---

An encoding name passed as an argument is spelled `utf8`.

**Why:** One spelling makes the encoding greppable; Node accepts them all.

```snipe

match:
  kind: string_fragment
  regex: '^(UTF-8|utf-8|UTF8|Utf8|Utf-8)$'
  inside: { kind: string, inside: { kind: arguments } }
message:
  what: "The encoding name `$$MATCH` is not spelled `utf8`"
  why: "Node accepts every spelling, but one spelling makes the encoding greppable and keeps the code consistent"
  after_fix: "It is written `utf8`, which Node reads as the same encoding; an API outside Node, such as `TextDecoder` in an old engine, may expect the hyphenated name, so check where the string goes"
fix: "utf8"
```

## Examples

### JavaScript

#### Don't

```js
const text = await readFile(path, "UTF-8");
```

#### Do

```js
const text = await readFile(path, "utf8");
```

### JSX

#### Don't

```jsx
const text = await readFile(path, "UTF-8");
```

#### Do

```jsx
const text = await readFile(path, "utf8");
```

### TypeScript

#### Don't

```ts
const text = await readFile(path, "UTF-8");
```

#### Do

```ts
const text = await readFile(path, "utf8");
```

### TSX

#### Don't

```tsx
const text = await readFile(path, "UTF-8");
```

#### Do

```tsx
const text = await readFile(path, "utf8");
```
