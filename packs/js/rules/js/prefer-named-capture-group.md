---
id: js/prefer-named-capture-group
title: "Name capture groups"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the group name is the author's choice"
fix_exception: value
stability: preview
ported_from: [eslint/prefer-named-capture-group]
since: 0.5.0
---

A capture group in a regular-expression literal is named (`(?<year>…)`) or non-capturing (`(?:…)`).

**Why:** A named group is read by name, so adding a group earlier in the pattern does not shift every index.

```snipe

match:
  kind: regex
  has: { kind: regex_pattern, regex: '(^|[^\\])\([^?]' }
message:
  what: "`$$MATCH` has a capture group that is read by position"
  why: "An unnamed group is found by index, so adding or removing a group earlier in the pattern shifts every later index and code reading `match[2]` silently reads the wrong part"
  after_fix: "Name each group `(?<name>...)` and read it as `match.groups.name`, or make it `(?:...)` if its value is never read; the names are your choice, and code that reads by index has to switch to them"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JavaScript

#### Don't

```js
const m = /(\d+)-(\d+)/.exec(s);
```

#### Do

```js
const m = /(?<from>\d+)-(?<to>\d+)/.exec(s);
```

### JSX

#### Don't

```jsx
const m = /(\d+)-(\d+)/.exec(s);
```

#### Do

```jsx
const m = /(?<from>\d+)-(?<to>\d+)/.exec(s);
```

### TypeScript

#### Don't

```ts
const m = /(\d+)-(\d+)/.exec(s);
```

#### Do

```ts
const m = /(?<from>\d+)-(?<to>\d+)/.exec(s);
```

### TSX

#### Don't

```tsx
const m = /(\d+)-(\d+)/.exec(s);
```

#### Do

```tsx
const m = /(?<from>\d+)-(?<to>\d+)/.exec(s);
```
