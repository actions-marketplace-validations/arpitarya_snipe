---
id: react/void-dom-elements-no-children
title: "Void elements have no children"
languages: [javascript, jsx, tsx]
fix: manual
fix_reason: "value: the children have to go somewhere else in the markup, which is the author's call"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-react/void-dom-elements-no-children]
since: 0.5.0
---

A void DOM element (`<br>`, `<img>`, `<input>`, …) has no children, no `children` prop and no `dangerouslySetInnerHTML`.

**Why:** React throws when a void element is given children.

```snipe
match:
  any:
    - kind: jsx_element
      has: { field: open_tag, has: { field: name, regex: '^(area|base|br|col|embed|hr|img|input|keygen|link|menuitem|meta|param|source|track|wbr)$' } }
    - kind: jsx_self_closing_element
      all:
        - has: { field: name, regex: '^(area|base|br|col|embed|hr|img|input|keygen|link|menuitem|meta|param|source|track|wbr)$' }
        - has: { kind: jsx_attribute, regex: '^(children|dangerouslySetInnerHTML)\b' }
message:
  what: "A void element such as `<br>` or `<img>` is given children (line $$LINE)"
  why: "A void element cannot hold content, and React throws an error when one is given children, so the page fails to render"
  after_fix: "You move the children next to the element or wrap both in a container; the content still appears, now beside the element instead of inside it"
```

## How to fix

1. Move the children next to the element, or wrap both in a container.

## Examples

### JavaScript

#### Don't

```js
const l = <br>Line</br>;
```

#### Do

```js
const l = <>Line<br /></>;
```

### JSX

#### Don't

```jsx
const l = <br>Line</br>;
```

#### Do

```jsx
const l = <>Line<br /></>;
```

### TSX

#### Don't

```tsx
const l = <br>Line</br>;
```

#### Do

```tsx
const l = <>Line<br /></>;
```
