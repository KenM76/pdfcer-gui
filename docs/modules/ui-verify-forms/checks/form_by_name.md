# `ui-verify/checks/form_by_name`

`a_form_bound_by_name_shows_its_values` — a dynamic XFA form whose fields
bind their data by name, as LiveCycle saves most forms, opens Form preview
with the data's values filled in.

# What it drives

A copy of `fixtures/xfa-by-name.pdf`, opened off-screen under `--no-input` by
`form_preview::launch` with no command rung. No field carries a `<bind>`, so
`tenant` and `rent` bind `once` by name through the data groups `form1/body`.

1. Require a `form-preview` line carrying `pages=1 values=2 merge_warnings=0`.
2. Require the `dialog:form-preview` region declared: the window showed.

# How it fails

A merge that binds only by data reference reads `values=0`. Falsified by
renaming the data elements so nothing matches: the check fails on `values=0`.
