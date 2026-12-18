---
id: sec-py/ml-unsafe-load
title: 'Model and array files are not unpickled'
languages: [python]
fix: suggest
fix_reason: "the reviewer confirms the arrays are not object arrays, which stop loading once allow_pickle is dropped; the pickle loaders (joblib, read_pickle) and safe_mode=False get no edit (the files must be converted)"
stability: preview
security: { cwe: [502], owasp: ["A08:2025"], severity: high }
since: 0.2.0
---

`numpy.load(allow_pickle=True)`, `joblib.load`, `pandas.read_pickle` and Keras `load_model(safe_mode=False)` are not used.

**Why:** Each one unpickles the file, so a model or dataset from anywhere else runs code on load (CWE-502).

```snipe
match:
  any:
    - kind: call
      all:
        - { has: { field: function, regex: '^(np|numpy)\.load$', pattern: $FN } }
        - has:
            field: arguments
            has:
              kind: keyword_argument
              pattern: $K
              all:
                - { has: { field: name, regex: '^allow_pickle$' } }
                - { has: { field: value, kind: 'true' } }
    - kind: call
      all: [{ has: { field: function, regex: '^joblib\.load$', pattern: $FN } }]
    - kind: call
      all: [{ has: { field: function, regex: '^(pd|pandas)\.read_pickle$', pattern: $FN } }]
    - kind: call
      all:
        - { has: { field: function, regex: '(^|\.)load_model$', pattern: $FN } }
        - has:
            field: arguments
            has:
              kind: keyword_argument
              all: [{ has: { field: name, regex: '^safe_mode$' } }, { has: { field: value, kind: 'false' } }]
message:
  what: "`$FN` loads a file in a format that can carry code"
  why: "Each of these unpickles the file or lets it run saved code, so a model or dataset from anywhere else runs code on load (CWE-502)"
  after_fix: "Dropping `allow_pickle` or `safe_mode=False` makes loading data-only, and object arrays then fail to load; `joblib.load` and `read_pickle` get no edit and need a format change such as `safetensors` or Parquet"
fix:
  - remove: $K
```

## How to fix

1. Save and load arrays with `np.save` / `np.load` without `allow_pickle`, and tensors with `safetensors`.
2. Store tables as Parquet or CSV, not pickle.
3. If the file must be a pickle, load only files your own pipeline wrote and check a signature first.

## Examples

### Python

#### Don't

```py
import numpy as np

arr = np.load(path, allow_pickle=True)
```

#### Do

```py
import numpy as np

arr = np.load(path)
```
