---
id: react/a11y-scope
title: "scope only on th"
languages: [javascript, jsx, tsx]
fix: auto
fix_reason: "scope is inert on any element but a td, so removing it changes nothing there; on a td the cell may need to become a `<th>`, so those findings stay suggest"
stability: preview
ported_from: [eslint-plugin-jsx-a11y/scope]
since: 0.5.0
---

The `scope` attribute is used only on `<th>`.

**Why:** Elsewhere it is invalid and ignored; on a `<td>` it suggests a header that screen readers will not find.

```snipe
match:
  kind: jsx_attribute
  regex: '^scope\b'
  inside: { any: [{kind: jsx_opening_element}, {kind: jsx_self_closing_element}], has: { field: name, regex: '^[a-z]' }, not: { has: { field: name, regex: '^th$' } } }
message:
  what: "`$$MATCH` is on an element that is not a `<th>`"
  why: "Elsewhere `scope` is invalid and ignored; on a `<td>` it suggests a header that screen readers will not find"
  after_fix: "Removes `scope`; it was ignored on this element, so nothing changes. On a `<td>` the cell may need to become a `<th>`, so that case is only suggested for you to confirm"
fix:
  - remove
auto_when:
  not:
    inside: { any: [{kind: jsx_opening_element}, {kind: jsx_self_closing_element}], has: { field: name, regex: '^td$' } }
```

## How to fix

1. On a `<td>`, make the cell a `<th>`, or remove `scope`.

## Examples

### JavaScript

#### Don't

```js
const c = <td scope="row">Total</td>;
```

#### Fixed

```js
const c = <td >Total</td>;
```

#### Do

```js
const c = <th scope="row">Total</th>;
```

### JSX

#### Don't

```jsx
const c = <td scope="row">Total</td>;
```

#### Fixed

```jsx
const c = <td >Total</td>;
```

#### Do

```jsx
const c = <th scope="row">Total</th>;
```

### TSX

#### Don't

```tsx
const c = <td scope="row">Total</td>;
```

#### Fixed

```tsx
const c = <td >Total</td>;
```

#### Do

```tsx
const c = <th scope="row">Total</th>;
```
