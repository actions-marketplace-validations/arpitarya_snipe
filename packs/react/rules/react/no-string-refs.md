---
id: react/no-string-refs
title: "No string refs"
languages: [javascript, jsx, tsx]
fix: manual
fix_reason: "the ref object has to be created where the component can reach it: a `useRef` in a function component, a `createRef` field in a class"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-react/no-string-refs]
since: 0.1.0
---

Refs are objects or callbacks, never strings (`ref="input"`, `this.refs.input`).

**Why:** String refs are legacy, slow, and removed in React 19.

```snipe
match:
  any:
    - kind: jsx_attribute
      regex: ^ref=["']
    - pattern: this.refs.$X
message:
  what: "`$$MATCH` is a string ref"
  why: "String refs are legacy, slow and removed in React 19, so the ref stops working on upgrade"
  after_fix: "You create the ref with `useRef` or `createRef`, pass it as `ref={…}` and read `.current`; the element is then reached through an object that React still supports"
```

## How to fix

1. Create a ref with `useRef` or `createRef`.
2. Pass it as `ref={…}` and read `.current`.

## Examples

### JavaScript

#### Don't

```js
const a = <input ref="name" />;
```

#### Do

```js
const a = <input ref={nameRef} />;
```

### JSX

#### Don't

```jsx
const a = <input ref="name" />;
```

#### Do

```jsx
const a = <input ref={nameRef} />;
```

### TSX

#### Don't

```tsx
const a = <input ref="name" />;
```

#### Do

```tsx
const a = <input ref={nameRef} />;
```
