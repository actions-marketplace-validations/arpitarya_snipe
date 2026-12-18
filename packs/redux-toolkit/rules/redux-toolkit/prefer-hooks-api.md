---
id: redux-toolkit/prefer-hooks-api
title: "Components read the store with hooks, not connect"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the component's props and its wrapper are rewritten as hook calls"
fix_exception: restructure
stability: preview
since: 0.1.0
---

`connect` is not imported from `react-redux`; function components use `useSelector` and
`useDispatch`.

**Why:** The hooks are simpler to read and type than `connect`'s wrapper and its `mapState` and `mapDispatch`
props. *Style Guide, Priority B: Use the React-Redux Hooks API.*

```snipe
match:
  kind: import_specifier
  has: { field: name, regex: ^connect$ }
  inside:
    kind: import_statement
    has: { field: source, regex: "^['\"]react-redux['\"]$" }
    stopBy: end
message:
  what: "`connect` is imported from `react-redux` to wrap a component (line $$LINE)"
  why: "`connect`'s wrapper with its `mapState` and `mapDispatch` props is harder to read and to type than hooks, and it adds a layer of wrapper components around each component"
  after_fix: "You call `useSelector` for each value `mapState` gave and `useDispatch` for each action, and export the component itself; the component then reads the store directly, so its props and its tests change"
```

## How to fix

1. In the component, call `useSelector` for each value `mapState` gave it, and `useDispatch` for the
   actions `mapDispatch` gave it.
2. Remove the `connect(…)` wrapper and export the component itself.

## Examples

### JavaScript

#### Don't

```js
import { connect } from 'react-redux';
```

#### Do

```js
import { useDispatch, useSelector } from 'react-redux';
```

### JSX

#### Don't

```jsx
import { connect } from 'react-redux';
```

#### Do

```jsx
import { useDispatch, useSelector } from 'react-redux';
```

### TypeScript

#### Don't

```ts
import { connect } from 'react-redux';
```

#### Do

```ts
import { useDispatch, useSelector } from 'react-redux';
```

### TSX

#### Don't

```tsx
import { connect } from 'react-redux';
```

#### Do

```tsx
import { useDispatch, useSelector } from 'react-redux';
```
