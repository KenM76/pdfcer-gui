# `pdfcer-gui-funnel` — the edit funnel as a feature crate reaches it

## Contract

`Funnel<E>` is `Copy` and holds five pointers the application fills once, in
`pdfcer-gui`'s `app::actions::funnel::funnel::<E>()`:

| Pointer | What the application does |
|---|---|
| `edit` | Runs the body once under the whole edit protocol, scoped to the document. |
| `edit_on_page` | The same, with the page-epoch bump narrowed to `page`'s content. |
| `decline` | Records a `Declined` on the status line. |
| `within_undo_depth` | Refuses (and records) a fold larger than one undo entry holds. |
| `fold_or_say` | Folds the last `pieces` commands into one undo entry, or adds the "takes several undo presses" sentence; de-duplicates the sentences. |

`run` / `run_on_page` take an `FnOnce` body returning
`Result<Vec<String>, F>` with `F: Into<E>`, so a verb returns the engine's
error and its refusal type absorbs it.

A feature crate's verbs take a `Funnel<ItsRefusal>` argument, or its `Host`
embeds one beside the crate's own pointers (pickers, panel queries).

## Why every pointer is required, not `Option`

The application has all five for every `E` from one generic constructor, so
an absent pointer is a state no caller can produce. An `Option` would make
every verb that folds or narrows to a page handle that impossible case, and
two split types would bring back the per-crate copies this crate replaces.

## Why it is generic, not a trait object

Each feature crate words its own refusals, so `E` differs per crate. The
application bounds `E` by `Display` and its `app::unlock::Refusal` (the
encryption test) and implements that trait on each crate's refusal type in
its wiring; this type needs neither bound. A boxed `dyn` refusal would move
that trait and its engine impls out of the application for no gain.

## Where it sits

Above `pdfcer-gui-base` (its pointers carry `OpenDoc` and `Declined`) and
below every feature crate whose verbs edit: measure, ocrdialog, printdialog,
pages, forms, annots and textedit each carry it in their `Host` (or take it
as an argument) and hand it nothing but their own refusal type. It holds no
behaviour, so it does not count against base's size ceiling.
`pdfcer-gui-measure::funnel` and `pdfcer-gui-ocrdialog::funnel` re-export it
at their old paths.

`Funnel::inert()` is the test double: it runs nothing, records nothing and
accepts every depth, for a test that reads what a verb or window raises.
