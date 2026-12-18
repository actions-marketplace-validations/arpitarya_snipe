---
id: js/prefer-response-static-json
title: "Response.json rather than new Response(JSON.stringify())"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "the response gains a `Content-Type: application/json` header"
stability: preview
ported_from: [eslint-plugin-unicorn/prefer-response-static-json]
since: 0.5.0
---

`new Response(JSON.stringify(x))` is written `Response.json(x)`.

**Why:** `Response.json` also sets the `Content-Type` header.

```snipe
match:
  pattern: "new Response(JSON.stringify($X))"
message:
  what: "`new Response(JSON.stringify($X))` builds a JSON response by hand"
  why: "The body is JSON but no `Content-Type: application/json` is set, so a client may treat it as plain text and not parse it"
  after_fix: "`Response.json($X)` sends the same body and adds the `application/json` header; clients that checked for no header, or code that set one afterwards, need a look"
fix: "Response.json($X)"
```

## Examples

### JavaScript

#### Don't

```js
return new Response(JSON.stringify(body));
```

#### Do

```js
return Response.json(body);
```

### JSX

#### Don't

```jsx
return new Response(JSON.stringify(body));
```

#### Do

```jsx
return Response.json(body);
```

### TypeScript

#### Don't

```ts
return new Response(JSON.stringify(body));
```

#### Do

```ts
return Response.json(body);
```

### TSX

#### Don't

```tsx
return new Response(JSON.stringify(body));
```

#### Do

```tsx
return Response.json(body);
```
