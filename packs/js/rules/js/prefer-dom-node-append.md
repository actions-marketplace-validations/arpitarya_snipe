---
id: js/prefer-dom-node-append
title: "append() rather than appendChild()"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`appendChild` returns the node and `append` returns nothing"
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-dom-node-append]
since: 0.5.0
---

`appendChild` is written `append` when its return value is not used.

**Why:** `append` also takes strings and several nodes.

```snipe
match:
  pattern: "$P.appendChild($N)"
  inside: { kind: expression_statement }
message:
  what: "`$P.appendChild(...)` is a statement that ignores the node it returns"
  why: "`appendChild` takes exactly one node, so adding text or several nodes needs extra calls or manual text nodes, which `append` accepts directly"
  after_fix: "`$P.append(...)` adds the same node; it returns nothing where `appendChild` returned the node, which this statement does not use"
fix: "$P.append($N)"
```

## Examples

### JavaScript

#### Don't

```js
list.appendChild(item);
```

#### Do

```js
list.append(item);
```

### JSX

#### Don't

```jsx
list.appendChild(item);
```

#### Do

```jsx
list.append(item);
```

### TypeScript

#### Don't

```ts
list.appendChild(item);
```

#### Do

```ts
list.append(item);
```

### TSX

#### Don't

```tsx
list.appendChild(item);
```

#### Do

```tsx
list.append(item);
```
