---
id: react/a11y-no-noninteractive-element-interactions
title: "Non-interactive elements have no handlers"
languages: [javascript, jsx, tsx]
fix: suggest
fix_reason: "the handler moves onto a new inner button, which changes markup, styling and focus order, so the reviewer confirms it; an element with no children gets no edit"
stability: preview
ported_from: [eslint-plugin-jsx-a11y/no-noninteractive-element-interactions]
since: 0.5.0
---

A non-interactive element (`<li>`, `<h1>`, `<img>`, `<main>`, …) without a role has no click or key handler.

**Why:** Its handler cannot be reached by keyboard, and assistive technology does not announce it as usable.

```snipe
match:
  all:
  - any:
    - {kind: jsx_opening_element}
    - {kind: jsx_self_closing_element}
  - has: {field: name, regex: '^(main|article|aside|nav|header|footer|section|h[1-6]|p|blockquote|figure|figcaption|img|li|ul|ol|dl|dt|dd|pre|table|tbody|thead|tfoot|tr|td|th|form|fieldset|label|hr|address|caption|dialog|legend|meter|output|progress|time)$', pattern: $EL}
  - has: {kind: jsx_attribute, regex: ^(onClick|onMouseDown|onMouseUp|onKeyPress|onKeyDown|onKeyUp)\b}
  - not:
      has: {kind: jsx_attribute, regex: ^role\b}
  - not:
      has: {kind: jsx_expression}
  - any:
    - kind: jsx_opening_element
      has: {kind: jsx_attribute, regex: ^(onClick|onMouseDown|onMouseUp|onKeyPress|onKeyDown|onKeyUp)\b, pattern: $A}
      inside:
        kind: jsx_element
        has: {field: close_tag, pattern: $CT}
    - {regex: '.'}
message:
  what: "`<$EL>` is non-interactive but has a click or key handler"
  why: "The handler cannot be reached by keyboard, and assistive technology does not announce the element as usable, so only mouse users can trigger it"
  after_fix: "Moves the handler onto a new inner `<button type=\"button\">` wrapping the children; this changes markup, styling and focus order, and an element with no children gets no edit"
fix:
  - remove: $A
  - insert-after: { target: match, text: '<button type="button" $A>' }
  - insert-before: { target: $CT, text: "</button>" }
```

## How to fix

1. Put a `<button>` (or link) inside the element and move the handler to it.

## Examples

### JavaScript

#### Don't

```js
const i = <li onClick={pick}>One</li>;
```

#### Fixed

```js
const i = <li ><button type="button" onClick={pick}>One</button></li>;
```

#### Do

```js
const i = <li><button type="button" onClick={pick}>One</button></li>;
```

### JSX

#### Don't

```jsx
const i = <li onClick={pick}>One</li>;
```

#### Fixed

```jsx
const i = <li ><button type="button" onClick={pick}>One</button></li>;
```

#### Do

```jsx
const i = <li><button type="button" onClick={pick}>One</button></li>;
```

### TSX

#### Don't

```tsx
const i = <li onClick={pick}>One</li>;
```

#### Fixed

```tsx
const i = <li ><button type="button" onClick={pick}>One</button></li>;
```

#### Do

```tsx
const i = <li><button type="button" onClick={pick}>One</button></li>;
```
