# `pdfcer-gui-measure/funnel`

The application's edit funnel as a feature crate reaches it.

## Contract

`Funnel<E>` is `Copy` and holds four pointers the application fills once,
in `pdfcer-gui`'s `app::actions::funnel::funnel::<E>()`:

| Pointer | What the application does |
|---|---|
| `edit` | Runs the body once under the whole edit protocol, scoped to the document. |
| `edit_on_page` | The same, with the page-epoch bump narrowed to `page`'s content. |
| `decline` | Records a `Declined` on the status line. |
| `within_undo_depth` | Refuses (and records) a fold larger than one undo entry holds. |

`run` / `run_on_page` take an `FnOnce` body returning
`Result<Vec<String>, F>` with `F: Into<E>`, so a verb returns the engine's
error and the crate's refusal type absorbs it.

## Why it is generic, not a trait object

Each feature crate words its own refusals, so `E` differs per crate. The
application bounds `E` by `Display` and its `app::unlock::Refusal`
(the encryption test); this type needs neither. A boxed `dyn` refusal would
move that trait and its engine impls out of the application for no gain.

## Who uses it

`pdfcer-gui-measure::actions` (ce dimensions). The older per-crate Hosts in
`pdfcer-gui-forms`, `-annots`, `-pages` and `-textedit` carry the same
pointers under their own types. It lives here, its only user, because
`pdfcer-gui-base` is at its size ceiling; sharing it means moving it to a
crate every feature crate depends on, offset by an equal move out of base.
