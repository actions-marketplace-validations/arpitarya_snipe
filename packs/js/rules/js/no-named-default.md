---
id: js/no-named-default
title: "import x rather than import { default as x }"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/no-named-default, eslint-plugin-import/no-named-default]
since: 0.5.0
---

A default import is not written `import { default as x }`.

**Why:** The plain default import says the same and is what every reader expects.

```snipe
match:
  kind: import_statement
  has:
    field: source
    pattern: $S
  not:
    regex: ^import\s+type
  all:
  - has:
      kind: import_clause
      not:
        has:
          kind: identifier
      has:
        kind: named_imports
        not:
          has:
            nthChild: 2
        has:
          kind: import_specifier
          has:
            field: name
            regex: ^default$
          all:
          - has:
              field: alias
              pattern: $X
message:
  what: "The default import `$X` from `$S` is written `{ default as $X }`"
  why: "The plain default import says the same and is what every reader expects, so the braces and `default as` only add noise"
  after_fix: "It becomes `import $X from $S;`; the same binding is imported, layout only"
fix: import $X from $S;
```

## Examples

### JavaScript

#### Don't

```js
import { default as React } from "react";
```

#### Do

```js
import React from "react";
```

### JSX

#### Don't

```jsx
import { default as React } from "react";
```

#### Do

```jsx
import React from "react";
```

### TypeScript

#### Don't

```ts
import { default as React } from "react";
```

#### Do

```ts
import React from "react";
```

### TSX

#### Don't

```tsx
import { default as React } from "react";
```

#### Do

```tsx
import React from "react";
```
