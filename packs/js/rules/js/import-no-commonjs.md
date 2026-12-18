---
id: js/import-no-commonjs
title: "No CommonJS require or exports"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "moving to ES modules changes how the file is loaded; the author converts it"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-import/no-commonjs]
since: 0.5.0
---

A module uses `import` and `export`, not `require()` at its top level, `module.exports` or `exports.x`. A `require` inside a function or a condition is left alone, as upstream's default allows.

**Why:** ES modules are statically analysable, and one module system per project avoids interop surprises.

```snipe
match:
  any:
    - kind: expression_statement
      all: [{ pattern: $STMT }]
      any:
        - pattern: "module.exports = $X;"
        - pattern: "exports.$P = $X;"
    - kind: lexical_declaration
      pattern: "const $A = require($S);"
      all: [{ pattern: $STMT }]
      inside: { kind: program }
transform:
  LINE: { replace: { source: $STMT, replace: '(?s)^([^{;\n]*?)\s*(?:[{;\n].*)?$', by: '$1' } }
message:
  what: "`$LINE` is CommonJS, not an ES module `import` or `export`"
  why: "ES modules can be analysed statically, and mixing module systems in one project invites interop surprises such as a missing default export"
  after_fix: "You turn `require` into `import` and `module.exports` or `exports.x` into `export`, and set the package's module type; the file then loads as an ES module, which changes how it can be loaded by others"
```

## How to fix

1. Replace `require` with `import` and `module.exports`/`exports.x` with `export`, and set the package's module type.

## Examples

### JavaScript

#### Don't

```js
const fs = require("node:fs");
module.exports = load;
```

#### Do

```js
import fs from "node:fs";
export default load;
```


### JSX

#### Don't

```jsx
const fs = require("node:fs");
module.exports = load;
```

#### Do

```jsx
import fs from "node:fs";
export default load;
```


### TypeScript

#### Don't

```ts
const fs = require("node:fs");
module.exports = load;
```

#### Do

```ts
import fs from "node:fs";
export default load;
```


### TSX

#### Don't

```tsx
const fs = require("node:fs");
module.exports = load;
```

#### Do

```tsx
import fs from "node:fs";
export default load;
```
