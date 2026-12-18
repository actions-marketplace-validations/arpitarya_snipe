---
id: js/no-angular-bypass-sanitization
title: "No Angular sanitiser bypass"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "only the author knows whether the value is trusted"
fix_exception: security
stability: preview
ported_from: [eslint-plugin-sonarjs/no-angular-bypass-sanitization]
since: 0.5.0
---

`DomSanitizer.bypassSecurityTrust*` is not called.

**Why:** A value marked trusted is inserted without sanitising, so user input becomes XSS.

```snipe

match:
  kind: call_expression
  has: { field: function, regex: '\.bypassSecurityTrust(Html|Style|Script|Url|ResourceUrl)$', pattern: $FN }
message:
  what: "`$FN` marks a value as trusted and switches off Angular's sanitiser for it"
  why: "A value marked trusted is inserted without sanitising, so if any part of it comes from a user it becomes cross-site scripting"
  after_fix: "You sanitise the value with `DomSanitizer.sanitize`, or show that it is a constant no user can influence; sanitising may strip markup or styles the page relied on, so check how it renders"
```

## How to fix

1. Sanitise the value with `DomSanitizer.sanitize`, or prove it is a constant the user cannot influence.

## Examples

### JavaScript

#### Don't

```js
this.html = this.sanitizer.bypassSecurityTrustHtml(input);
```

#### Do

```js
this.html = this.sanitizer.sanitize(SecurityContext.HTML, input);
```

### JSX

#### Don't

```jsx
this.html = this.sanitizer.bypassSecurityTrustHtml(input);
```

#### Do

```jsx
this.html = this.sanitizer.sanitize(SecurityContext.HTML, input);
```

### TypeScript

#### Don't

```ts
this.html = this.sanitizer.bypassSecurityTrustHtml(input);
```

#### Do

```ts
this.html = this.sanitizer.sanitize(SecurityContext.HTML, input);
```

### TSX

#### Don't

```tsx
this.html = this.sanitizer.bypassSecurityTrustHtml(input);
```

#### Do

```tsx
this.html = this.sanitizer.sanitize(SecurityContext.HTML, input);
```
