---
id: django/django-exclude-with-model-form
title: "ModelForm lists fields, not exclude"
languages: [python]
fix: manual
fix_reason: "the fields to list are the author's"
fix_exception: value
stability: preview
ported_from: [ruff/DJ006]
since: 0.5.0
---

A `ModelForm`'s `Meta` names the fields it uses in `fields`, not the ones it leaves out in `exclude`.

**Why:** With `exclude`, a field added to the model later appears in the form — and is writable by users — without anyone deciding so.

```snipe
match:
  kind: assignment
  has: { field: left, regex: '^exclude$' }
  inside:
    kind: expression_statement
    inside:
      kind: block
      inside:
        kind: class_definition
        has: { field: name, regex: '^Meta$' }
        inside: { kind: block, inside: { kind: class_definition, has: { field: superclasses, regex: 'ModelForm' } } }
message:
  what: "The form's `Meta` leaves fields out with `exclude` instead of listing the ones it uses (line $$LINE)"
  why: "With `exclude`, a field added to the model later shows up in the form and is writable by users without anyone deciding so, which can expose or overwrite sensitive data"
  after_fix: "You name each field the form shows in `fields = [...]`; the form keeps working for those fields and a new model field stays out of it until you add it"
```

## How to fix

1. Replace `exclude` with `fields = [...]` naming each field the form shows.

## Examples

### Python

#### Don't

```python
class BookForm(forms.ModelForm):
    class Meta:
        model = Book
        exclude = ['owner']
```

#### Do

```python
class BookForm(forms.ModelForm):
    class Meta:
        model = Book
        fields = ['title', 'author']
```
