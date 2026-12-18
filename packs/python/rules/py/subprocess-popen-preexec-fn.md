---
id: py/subprocess-popen-preexec-fn
title: "No preexec_fn"
languages: [python]
fix: manual
fix_reason: "what replaces the function (`start_new_session`, `process_group`, `user`) depends on what it does"
fix_exception: restructure
stability: preview
ported_from: [ruff/PLW1509]
since: 0.5.0
---

`subprocess` calls do not pass `preexec_fn`.

**Why:** It is not safe with threads and can deadlock the child; the newer keyword arguments cover most uses.

```snipe
match:
  kind: keyword_argument
  has: {field: name, regex: '^preexec_fn$'}
  not: {has: {field: value, kind: none}}
  all: [{has: {field: value, pattern: $V}}]
  inside: {kind: argument_list, inside: {kind: call, has: {field: function, regex: '^subprocess\.(Popen|run|call|check_call|check_output)$'}}}
message:
  what: "`preexec_fn=$V` runs Python code in the child between fork and exec"
  why: "It is not safe with threads and can deadlock the child process, which is why the newer keyword arguments exist"
  after_fix: "You replace it with the keyword that does what the function did (`start_new_session`, `process_group`, `user` or `umask`); the child is started without running Python code in it, so what the function did has to map onto one of those"
```

## How to fix

1. Replace it with the keyword that does what the function did (`start_new_session=True`, `process_group=0`, `user=`, `umask=`).

## Examples

### Python

#### Don't

```python
subprocess.Popen(cmd, preexec_fn=os.setsid)
```

#### Do

```python
subprocess.Popen(cmd, start_new_session=True)
```
