---
id: react/jsx-filename-extension
title: "JSX lives in .jsx and .tsx files"
languages: [javascript]
files: ["**/*.js"]
fix: manual
fix_reason: "restructure: the file is renamed, and every import of it follows"
fix_exception: restructure
file_wide: true
stability: preview
ported_from: [eslint-plugin-react/jsx-filename-extension]
since: 0.5.0
---

A `.js` file contains no JSX; JSX goes in a `.jsx` file (or `.tsx`). The rule reports the file once.

**Why:** The extension tells tools and readers that the file needs a JSX transform.

```snipe
match:
  kind: program
  has: { stopBy: end, any: [{ kind: jsx_element }, { kind: jsx_self_closing_element }] }
message:
  what: "This `.js` file contains JSX (line $$LINE)"
  why: "The extension tells tools and readers whether a file needs a JSX transform; a `.js` file holding JSX can fail to parse or be skipped by tools that rely on the extension"
  after_fix: "You rename the file to `.jsx` and update every import that names the extension; the code is unchanged and tools then know it holds JSX"
```

## How to fix

1. Rename the file to `.jsx`.
2. Update the imports that name the extension.

## Examples

### JavaScript

#### Don't

```js path=src/Button.js
export const Button = () => <button type="button" />;
```

#### Do

```js path=src/Button.js
export const label = "Save";
```
