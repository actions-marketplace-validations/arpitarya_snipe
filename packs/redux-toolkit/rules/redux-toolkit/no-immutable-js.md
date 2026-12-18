---
id: redux-toolkit/no-immutable-js
title: "State is plain JavaScript, not Immutable.js"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "every read and update of the state is rewritten for plain objects"
fix_exception: restructure
stability: preview
since: 0.1.0
---

Nothing is imported from `immutable` (Immutable.js).

**Why:** Immutable.js values spread through the code that reads them, need conversion at every boundary and
don't serialize as plain data; Redux Toolkit's Immer gives immutable updates on plain objects. *Style
Guide, Priority B: Use Plain JavaScript Objects for State.*

```snipe
match:
  kind: import_statement
  has: { field: source, regex: "^['\"]immutable['\"]$" }
message:
  what: "This line imports from `immutable` (Immutable.js) (line $$LINE)"
  why: "Immutable.js values spread through every piece of code that reads the state, need conversion at each boundary and do not serialize as plain data, which breaks the DevTools and persistence"
  after_fix: "You store the state as plain objects and arrays and write updates with Redux Toolkit's Immer in `createSlice`; every read such as `state.get('a')` becomes property access, so the state code is rewritten"
```

## How to fix

1. Store the state as plain objects and arrays (`fromJS(x).toJS()` once, at the boundary).
2. Rewrite the reducers with `createSlice`, and the reads (`state.get('a')`) as property access.

## Examples

### JavaScript

#### Don't

```js
import { Map } from 'immutable';
```

#### Do

```js
import { createSlice } from '@reduxjs/toolkit';
```

### JSX

#### Don't

```jsx
import { Map } from 'immutable';
```

#### Do

```jsx
import { createSlice } from '@reduxjs/toolkit';
```

### TypeScript

#### Don't

```ts
import { Map } from 'immutable';
```

#### Do

```ts
import { createSlice } from '@reduxjs/toolkit';
```

### TSX

#### Don't

```tsx
import { Map } from 'immutable';
```

#### Do

```tsx
import { createSlice } from '@reduxjs/toolkit';
```
