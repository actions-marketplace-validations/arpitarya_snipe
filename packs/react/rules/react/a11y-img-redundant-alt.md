---
id: react/a11y-img-redundant-alt
title: "Alt text does not say \"image\""
languages: [javascript, jsx, tsx]
fix: manual
fix_reason: "the better description is the author's"
fix_exception: authored
stability: preview
ported_from: [eslint-plugin-jsx-a11y/img-redundant-alt]
since: 0.5.0
---

An `<img>`'s `alt` does not contain the words image, photo or picture.

**Why:** Screen readers already announce an image as one; "image of" is said twice.

```snipe
match:
  kind: jsx_attribute
  regex: '^alt=["''].*\b([Ii][Mm][Aa][Gg][Ee]|[Pp][Hh][Oo][Tt][Oo]|[Pp][Ii][Cc][Tt][Uu][Rr][Ee])\b'
  inside:
    any: [{kind: jsx_opening_element}, {kind: jsx_self_closing_element}]
    has: { field: name, regex: '^img$' }
    not: { has: { kind: jsx_attribute, regex: '^aria-hidden(=(["'']true|\{\s*true)|$)' } }
message:
  what: "`$$MATCH` names the element an image, photo or picture"
  why: "Screen readers already announce an `<img>` as an image, so the user hears \"image\" twice, once from the reader and once from the alt text"
  after_fix: "You rewrite the `alt` to say what the image shows without naming its type; it is then announced once, with just the description"
```

## How to fix

1. Describe what the image shows without saying it is an image.

## Examples

### JavaScript

#### Don't

```js
const p = <img src="cat.jpg" alt="Photo of a cat" />;
```

#### Do

```js
const p = <img src="cat.jpg" alt="A cat asleep on a sofa" />;
```

### JSX

#### Don't

```jsx
const p = <img src="cat.jpg" alt="Photo of a cat" />;
```

#### Do

```jsx
const p = <img src="cat.jpg" alt="A cat asleep on a sofa" />;
```

### TSX

#### Don't

```tsx
const p = <img src="cat.jpg" alt="Photo of a cat" />;
```

#### Do

```tsx
const p = <img src="cat.jpg" alt="A cat asleep on a sofa" />;
```
