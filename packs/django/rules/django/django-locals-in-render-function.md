---
id: django/django-locals-in-render-function
title: "No locals() as a template context"
languages: [python]
fix: manual
fix_reason: "the context's keys are the author's to list"
fix_exception: value
stability: preview
ported_from: [ruff/DJ003]
since: 0.5.0
---

`render()` is not passed `locals()` as its context.

**Why:** It sends every local variable to the template, hiding what the template uses and leaking more than it needs.

```snipe
match:
  any:
    - pattern: render($R, $T, locals())
    - pattern: render($R, $T, context=locals())
message:
  what: "`render()` hands every local variable to the template `$T` through `locals()`"
  why: "The template can read any variable in the view, including ones never meant for it, and a reader cannot tell which names the template needs, so a rename or removal breaks it without warning"
  after_fix: "You write a dict of exactly the names the template uses; the page renders the same, and any variable the template read by accident now needs adding or shows up empty"
```

## How to fix

1. Pass a dict of the names the template uses.

## Examples

### Python

#### Don't

```python
def view(request):
    items = load()
    return render(request, 'list.html', locals())
```

#### Do

```python
def view(request):
    items = load()
    return render(request, 'list.html', {'items': items})
```
