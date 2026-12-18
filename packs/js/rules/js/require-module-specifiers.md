---
id: js/require-module-specifiers
title: "No empty import specifier list"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-unicorn/require-module-specifiers]
since: 0.5.0
---

An import does not carry an empty `{}`: `import {} from "m"` is the side-effect import `import "m"`, and `import a, {} from "m"` is `import a from "m"`.

**Why:** An empty list reads as if names were forgotten; the plain form says the module is loaded for its effects.

```snipe
match:
  any:
    - pattern: "import {} from $S"
      all: [{ pattern: $BARE }]
    - pattern: "import $D, {} from $S"
      all: [{ pattern: $DEF }]
message:
  what: "This import from `$S` has an empty `{}` specifier list"
  why: "An empty list reads as if names were forgotten, while the plain `import \"m\"` form says the module is loaded only for its effects"
  after_fix: "The empty braces are removed (`import \"m\"` or `import a from \"m\"`); the module loads exactly as before, so behaviour is the same"
fix:
  - replace: { target: $BARE, with: "import $S;" }
  - replace: { target: $DEF, with: "import $D from $S;" }
```

## Examples

### JavaScript

#### Don't

```js
import {} from "./polyfills.js";
import React, {} from "react";
```

#### Do

```js
import "./polyfills.js";
import React from "react";
```


### JSX

#### Don't

```jsx
import {} from "./polyfills.js";
import React, {} from "react";
```

#### Do

```jsx
import "./polyfills.js";
import React from "react";
```


### TypeScript

#### Don't

```ts
import {} from "./polyfills.js";
import React, {} from "react";
```

#### Do

```ts
import "./polyfills.js";
import React from "react";
```


### TSX

#### Don't

```tsx
import {} from "./polyfills.js";
import React, {} from "react";
```

#### Do

```tsx
import "./polyfills.js";
import React from "react";
```
