---
id: js/prefer-modern-dom-apis
title: "before/replaceWith rather than insertBefore/replaceChild"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`replaceChild` returns the old node and throws when it is not a child of that parent"
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-modern-dom-apis]
since: 0.5.0
---

`parent.replaceChild(new, old)` is written `old.replaceWith(new)`. Upstream also covers `insertBefore` and `insertAdjacent*`; this port covers `replaceChild`.

**Why:** The modern method needs no reference to the parent and reads in the order things happen.

```snipe

match:
  pattern: $P.replaceChild($N, $O)
message:
  what: "`$P.replaceChild($N, $O)` replaces a node through a reference to its parent"
  why: "The call needs the parent in hand and throws if `$O` is not a child of `$P`, and its argument order (new node first, old second) is easy to swap"
  after_fix: "`$O.replaceWith($N)` does the same without naming the parent; it returns nothing where `replaceChild` returned the old node, and it works on whatever parent `$O` has, so code that uses the return value or relies on the throw needs review"
fix: "$O.replaceWith($N)"
```

## Examples

### JavaScript

#### Don't

```js
list.replaceChild(fresh, stale);
```

#### Do

```js
stale.replaceWith(fresh);
```

### JSX

#### Don't

```jsx
list.replaceChild(fresh, stale);
```

#### Do

```jsx
stale.replaceWith(fresh);
```

### TypeScript

#### Don't

```ts
list.replaceChild(fresh, stale);
```

#### Do

```ts
stale.replaceWith(fresh);
```

### TSX

#### Don't

```tsx
list.replaceChild(fresh, stale);
```

#### Do

```tsx
stale.replaceWith(fresh);
```
