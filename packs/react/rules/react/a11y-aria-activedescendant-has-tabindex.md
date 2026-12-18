---
id: react/a11y-aria-activedescendant-has-tabindex
title: "An element with aria-activedescendant is focusable"
languages: [javascript, jsx, tsx]
fix: suggest
fix_reason: "whether the element joins the tab order (0) or is focused from code only (-1) is the reviewer's choice"
stability: preview
ported_from: [eslint-plugin-jsx-a11y/aria-activedescendant-has-tabindex]
since: 0.5.0
---

A non-interactive element with `aria-activedescendant` also has a `tabIndex`.

**Why:** `aria-activedescendant` points focus into the element's children; it does nothing if the element itself can never be focused.

```snipe
match:
  all:
  - any:
    - {kind: jsx_opening_element}
    - {kind: jsx_self_closing_element}
  - has: {field: name, regex: '^[a-z]', pattern: $N}
  - not:
      has: {field: name, regex: ^(a|area|button|input|select|textarea|option|summary|details|iframe|embed|audio|video)$}
  - has: {kind: jsx_attribute, regex: ^aria-activedescendant\b}
  - not:
      has: {kind: jsx_attribute, regex: ^tabIndex\b}
  - not:
      has: {kind: jsx_expression}
message:
  what: "`<$N>` sets `aria-activedescendant` but has no `tabIndex`"
  why: "`aria-activedescendant` points focus into an element's children, but an element that can never be focused never receives the keys, so the attribute does nothing for keyboard users"
  after_fix: "Adds `tabIndex={0}` (the element joins the tab order) or `tabIndex={-1}` (focused from code only); you choose, and the first changes keyboard navigation order"
fix:
  choices:
    - label: in the tab order
      fix:
        - insert-after: { target: $N, text: " tabIndex={0}" }
    - label: focused from code
      fix:
        - insert-after: { target: $N, text: " tabIndex={-1}" }
```

## How to fix

1. Add `tabIndex={0}` (or `-1` if it is focused from code only).

## Examples

### JavaScript

#### Don't

```js
const l = <div aria-activedescendant={id} />;
```

#### Fixed (in the tab order)

```js
const l = <div tabIndex={0} aria-activedescendant={id} />;
```

#### Fixed (focused from code)

```js
const l = <div tabIndex={-1} aria-activedescendant={id} />;
```

#### Do

```js
const l = <div aria-activedescendant={id} tabIndex={0} />;
```

### JSX

#### Don't

```jsx
const l = <div aria-activedescendant={id} />;
```

#### Fixed (in the tab order)

```jsx
const l = <div tabIndex={0} aria-activedescendant={id} />;
```

#### Fixed (focused from code)

```jsx
const l = <div tabIndex={-1} aria-activedescendant={id} />;
```

#### Do

```jsx
const l = <div aria-activedescendant={id} tabIndex={0} />;
```

### TSX

#### Don't

```tsx
const l = <div aria-activedescendant={id} />;
```

#### Fixed (in the tab order)

```tsx
const l = <div tabIndex={0} aria-activedescendant={id} />;
```

#### Fixed (focused from code)

```tsx
const l = <div tabIndex={-1} aria-activedescendant={id} />;
```

#### Do

```tsx
const l = <div aria-activedescendant={id} tabIndex={0} />;
```
