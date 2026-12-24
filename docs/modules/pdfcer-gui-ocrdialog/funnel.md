# `pdfcer-gui-ocrdialog/funnel`

The application's edit funnel as the OCR-layer and prepress verbs reach it.

## Contract

`Funnel<E>` is `Copy` and holds four pointers the application fills once, in
`pdfcer-gui`'s `app::actions::funnel::scan_funnel::<E>()`:

| Pointer | What the application does |
|---|---|
| `edit` | Runs the body once under the whole edit protocol, scoped to the document. |
| `decline` | Records a `Declined` on the status line. |
| `within_undo_depth` | Refuses (and records) a fold larger than one undo entry holds. |
| `fold_or_say` | Folds the last `pieces` commands into one undo entry, or adds the "takes several undo presses" sentence; de-duplicates the sentences. |

`run` takes an `FnOnce` body returning `Result<Vec<String>, F>` with
`F: Into<E>`, so a verb returns the engine's error and its refusal type
absorbs it.

## Why it is generic, not a trait object

`E` is the verb's refusal type (`ocrlayers::WriteError`, `RemoveError`, or
`EditError` for prepress). The application bounds it by `Display` and its
`app::unlock::Refusal`, and implements that trait on the OCR refusals in its
app wiring in `app/actions/ocrlayers.rs`; this type needs neither bound.

## Who uses it

`ocrlayers` (this crate) and `pdfcer-gui-printdialog`'s `prepress::apply`
and `preflightfix`, which reach it through printdialog's existing dependency
on this crate. It is the same shape as `pdfcer-gui-measure/funnel` without
`edit_on_page` (no verb here is page-scoped) and with `fold_or_say` (the Ink
Manager folds). One shared home for both waits on a crate every feature crate
depends on other than `pdfcer-gui-base`, which is at its size ceiling.
