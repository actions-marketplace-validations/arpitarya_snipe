---
id: ts/triple-slash-reference
title: "No /// <reference path> directives"
languages: [typescript, tsx]
fix: manual
fix_reason: "restructure: a `/// <reference path>` brings a script's globals into scope, which an `import` does not; the replacement is turning that file into a module and importing what it exports (W-162)"
fix_exception: restructure
stability: preview
ported_from: [typescript-eslint/triple-slash-reference]
since: 0.1.0
---

Files are connected with `import`, not `/// <reference path="…" />`.

**Why:** Reference directives predate ES modules and hide dependencies from bundlers and other
tools.

```snipe
match:
  kind: comment
  regex: ^///\s*<reference\s+path=
message:
  what: "`$$MATCH` pulls a file in with a reference directive"
  why: "Reference directives predate ES modules and hide dependencies from bundlers and other tools, which only follow `import`"
  after_fix: "Replace it with an `import` of the module it pointed to; a reference also brings a script's globals into scope, which an `import` does not, so the file may need to become a module"
```

## How to fix

1. Replace the directive with an `import` of the module it pointed to.

## Examples

### TypeScript

#### Don't

```ts
/// <reference path="./globals.d.ts" />
export const x = 1;
```

#### Do

```ts
import "./globals";
export const x = 1;
```

### TSX

#### Don't

```tsx
/// <reference path="./globals.d.ts" />
export const x = 1;
```

#### Do

```tsx
import "./globals";
export const x = 1;
```
