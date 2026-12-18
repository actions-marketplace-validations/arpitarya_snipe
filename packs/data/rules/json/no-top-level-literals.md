---
id: json/no-top-level-literals
title: "A JSON file is an object or an array at the top"
languages: [json]
fix: manual
fix_reason: "the value belongs under a key the author picks, or in an array"
fix_exception: value
stability: preview
ported_from: [biome/style/noTopLevelLiterals, eslint-plugin-json/top-level-interop]
since: 0.5.1
---

The top-level value of a JSON file is an object or an array, not a string, a number, `true`, `false` or `null`. Behaviour of Biome's `noTopLevelLiterals`.

**Why:** RFC 4627 allowed only an object or an array at the top; a parser written for it, and many tools that read config files, reject anything else.

```snipe
target: $
assert: { type: [object, array] }
message:
  what: "The top-level value `$VALUE` is a literal, not an object or array"
  why: "RFC 4627 allowed only an object or an array at the top, so a parser written for it, and many tools that read config files, reject any other top-level value"
  after_fix: "You wrap the value under a key you choose, or in an array; the file then parses in strict tools, and whatever reads it must look under that key"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### JSON

#### Don't

```json
"production"
```

#### Do

```json
{ "mode": "production" }
```
