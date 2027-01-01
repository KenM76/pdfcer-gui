//! # `fieldclip` — **cut, copy and paste a FORM FIELD**
//!
//! ## What this closes
//!
//! **Ken, 2026-08-29:** *"wire the request. ctrl v for paste as new. ctrl shift
//! v for paste as duplicate."* — `OPERATOR_REQUESTS.md` **O58**.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/fieldclip.md`.

use pdfcer_forms::formclip::{
    FieldClip, FieldClipSet, FieldCopyNaming, FieldPastePolicy, FieldSetPastePolicy, PasteTooltip,
};
use pdfcer_gui_foundation::pagespace::PagePt;
use pdfcer_model::page_tree::Rect;

use pdfcer_gui_base::fieldaction::FieldAction;
use pdfcer_gui_base::opendoc::OpenDoc;

/// The app's clipboard slot and paste rule, which the field clip shares with
/// every other clip kind: one slot holds one thing.
#[derive(Clone, Copy)]
pub struct Host {
    /// Put `fields` in the clipboard slot, replacing whatever it held.
    pub store: fn(&egui::Context, ClippedFields),
    /// The fields the slot holds; `None` when it holds no field.
    pub read: fn(&egui::Context) -> Option<ClippedFields>,
    /// How far a same-page paste or a duplicate is displaced, in PDF points.
    pub offset_pt: f64,
}

/// Which of the two pastes the operator asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteAs {
    /// `Ctrl+V` — a new, independent field carrying a fresh name.
    NewField,
    /// `Ctrl+Shift+V` — another widget of the field that was copied.
    Duplicate,
}

pub use pdfcer_gui_base::refusals::fieldclip::Refusal;

/// What the clipboard is holding when a form field was copied.
#[derive(Debug, Clone, PartialEq)]
pub struct ClippedField {
    /// `FieldClip::to_bytes` — magic `PDFCERFLD…`, versioned, count-guarded.
    pub bytes: Vec<u8>,
    /// The source field's fully-qualified name.
    ///
    /// Carried rather than re-read from the clip on every glance: it seeds the
    /// candidate name for a new-field paste, addresses the field for a
    /// duplicate, and names the field in the OS-clipboard marker.
    pub name: String,
    /// The 0-based page it came from.
    ///
    /// Carried for [`Host::offset_pt`]'s rule: a
    /// paste onto the same page offsets so the copy is visible, a paste onto a
    /// different one lands in place because *where it was on sheet 1* is the
    /// whole point of copying it to sheet 12.
    pub page: usize,
    /// The source widget's `/Rect`, in PDF user space — where the paste is
    /// measured from.
    pub rect: Rect,
    /// How many widgets the clip carries.
    ///
    /// `> 1` means a radio group, and it changes what a paste rectangle
    /// *means* — see the module header. Carried so a caller can ask without
    /// deserialising.
    pub widgets: usize,
    /// Whether the field brings a calculation or format script with it.
    ///
    /// The one thing worth knowing **before** the press, and the operator
    /// cannot see it: a field in a calculation chain looks identical to one
    /// that is not. The engine can say a script is coming and deliberately does
    /// **not** resolve the field names inside it — Acrobat is documented
    /// silently dropping a copied script that references a field the target
    /// lacks, discovered only on reopen, and naming the uncertainty beats
    /// half-analysing it.
    pub carries_actions: bool,
}

/// What the clipboard holds when form fields were copied.
#[derive(Debug, Clone, PartialEq)]
pub struct ClippedFields {
    /// One per field, never empty, the primary last.
    pub fields: Vec<ClippedField>,
    /// `FieldClipSet::to_bytes` of them all, copied by `copy_fields` so a
    /// font or resource they share travels once.
    pub set: Vec<u8>,
}

/// **Copy the selected form fields**, writing them to the shared clipboard.
/// Returns the primary's clip.
pub fn copy(host: Host, ctx: &egui::Context, doc: &OpenDoc) -> Result<ClippedField, Refusal> {
    let all = read_selected(doc)?;
    let fields = all.len();
    let Some(clipped) = all.last().cloned() else {
        return Err(Refusal::NothingSelected);
    };
    let set = copy_set(doc, &all)?;
    (host.store)(ctx, ClippedFields { fields: all, set });
    // AND THE OS CLIPBOARD, WITHOUT WHICH CTRL+V DOES NOT ARRIVE AT ALL.
    //
    // Not a courtesy to other applications: `egui-winit` pushes `Event::Paste`
    // **only if the OS clipboard holds non-empty text**, and swallows the
    // keystroke otherwise — so with nothing here, whether a field paste works
    // depends on what the operator last copied in Notepad.
    //
    // ⇒ Found by driving on the day this module was written, with the trap
    // already documented in the RAG and already handled one function away in
    // `clipboard::copy_content`. See `text::fieldclip::os_marker`.
    ctx.copy_text(if fields > 1 {
        crate::text::fieldclip::os_marker_many(fields)
    } else {
        crate::text::fieldclip::os_marker(&clipped.name)
    });
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "fieldclip-copy name={} page={} widgets={} actions={} bytes={} fields={fields}",
            clipped.name,
            clipped.page,
            clipped.widgets,
            clipped.carries_actions,
            clipped.bytes.len()
        )
    });
    Ok(clipped)
}

/// **Cut the selected form fields** — copy them, then raise the delete of
/// every selected box, which the caller queues.
pub fn cut(
    host: Host,
    ctx: &egui::Context,
    doc: &OpenDoc,
) -> Result<(ClippedField, Option<FieldAction>), Refusal> {
    let clipped = copy(host, ctx, doc)?;
    let boxes = doc.field_set.all(doc.selected_field.as_ref());
    let delete = FieldAction::delete_selected(boxes);
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("fieldclip-cut name={}", clipped.name)
    });
    Ok((clipped, delete))
}

/// **Paste the clipboard's form field onto `page`**, in one of the two senses,
/// as the action the caller queues.
pub fn paste(
    host: Host,
    ctx: &egui::Context,
    doc: &OpenDoc,
    page: usize,
    mode: PasteAs,
    // Where the pointer is, in PDF user space, or `None` when the canvas has
    // never drawn. `OPERATOR_REQUESTS.md` O73; resolved once by
    // `pdfcer_gui_clipverbs::clipboard::paste` so all three paste kinds land in the
    // same place for the same reason.
    target: Option<PagePt>,
) -> Result<FieldAction, Refusal> {
    let Some(ClippedFields {
        fields: mut all,
        set,
    }) = (host.read)(ctx)
    else {
        return Err(Refusal::NothingCopied);
    };
    let d = host.offset_pt;
    if all.len() > 1 {
        // Several fields keep their layout: the set's bounding box is placed
        // by the one-field rule and every box moves with it.
        let from = all.last().map_or(page, |c| c.page);
        let action = paste_set(page, set, mode, |bbox| {
            let at = placed_rect(bbox, from, page, target, d);
            (at.llx, at.lly)
        })?;
        trace_many("paste", mode, page, all.len());
        return Ok(action);
    }
    let Some(clipped) = all.pop() else {
        return Err(Refusal::NothingCopied);
    };

    let rect = placed_rect(clipped.rect, clipped.page, page, target, d);
    let policy = policy_for(doc, &clipped, mode, &[]);

    let action = FieldAction::Paste {
        page,
        rect,
        clip: clipped.bytes.clone(),
        policy: Box::new(policy),
    };
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "fieldclip-paste mode={mode:?} page={page} from_page={} widgets={}",
            clipped.page, clipped.widgets
        )
    });
    Ok(action)
}

/// **Duplicate the selected form fields** — `edit.duplicate` — as new
/// fields offset on their own pages, without touching the clipboard, as the
/// action the caller queues.
pub fn duplicate(host: Host, doc: &OpenDoc) -> Result<FieldAction, Refusal> {
    let all = read_selected(doc)?;
    let d = host.offset_pt;
    if let [first, rest @ ..] = all.as_slice()
        && !rest.is_empty()
        && rest.iter().all(|c| c.page == first.page)
    {
        let set = copy_set(doc, &all)?;
        let action = paste_set(first.page, set, PasteAs::NewField, |bbox| {
            (bbox.llx + d, bbox.lly - d)
        })?;
        trace_many("duplicate", PasteAs::NewField, first.page, all.len());
        return Ok(action);
    }
    let mut items = items(doc, &all, PasteAs::NewField, |c| (c.page, d, -d));
    let page = items.first().map_or(0, |i| i.page);
    trace_many("duplicate", PasteAs::NewField, page, items.len());
    let action = match (items.pop(), items.is_empty()) {
        (Some(one), true) => FieldAction::Paste {
            page: one.page,
            rect: one.rect,
            clip: one.clip,
            policy: one.policy,
        },
        (Some(last), false) => {
            items.push(last);
            FieldAction::PasteMany { items }
        }
        (None, _) => return Err(Refusal::NothingSelected),
    };
    Ok(action)
}

/// One `FieldPaste` per clip, placed by `at`'s page and displacement, new
/// names unique across the batch as well as the document.
fn items(
    doc: &OpenDoc,
    all: &[ClippedField],
    mode: PasteAs,
    at: impl Fn(&ClippedField) -> (usize, f64, f64),
) -> Vec<pdfcer_gui_base::fieldaction::FieldPaste> {
    let mut named: Vec<String> = Vec::new();
    all.iter()
        .map(|c| {
            let policy = policy_for(doc, c, mode, &named);
            if let FieldPastePolicy::NewField { name, .. } = &policy {
                named.push(name.clone());
            }
            let (page, dx, dy) = at(c);
            pdfcer_gui_base::fieldaction::FieldPaste {
                page,
                rect: moved(c.rect, dx, dy),
                clip: c.bytes.clone(),
                policy: Box::new(policy),
            }
        })
        .collect()
}

fn trace_many(verb: &str, mode: PasteAs, page: usize, fields: usize) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("fieldclip-{verb}-many mode={mode:?} page={page} fields={fields}")
    });
}

/// The engine's one-closure copy of every field in `all`.
fn copy_set(doc: &OpenDoc, all: &[ClippedField]) -> Result<Vec<u8>, Refusal> {
    let names: Vec<&str> = all.iter().map(|c| c.name.as_str()).collect();
    doc.session
        .forms()
        .copy_fields(&names)
        .map(|set| set.to_bytes())
        .map_err(|e| Refusal::EngineRefused(e.to_string()))
}

/// The paste of `set` onto `page` as `mode`, its bounding box's lower-left
/// at `origin(bbox)`. New names are the engine's to choose and disclose.
fn paste_set(
    page: usize,
    set: Vec<u8>,
    mode: PasteAs,
    origin: impl FnOnce(Rect) -> (f64, f64),
) -> Result<FieldAction, Refusal> {
    let bbox = FieldClipSet::from_bytes(&set)
        .map_err(|e| Refusal::EngineRefused(e.to_string()))?
        .bbox()
        .ok_or(Refusal::NoGeometry)?;
    let policy = match mode {
        // The same three decisions as one field's `policy_for`, for each.
        PasteAs::NewField => FieldSetPastePolicy::NewFields {
            names: None,
            naming: FieldCopyNaming::default(),
            tooltip: PasteTooltip::Carry,
            copy_value: false,
            copy_actions: true,
        },
        PasteAs::Duplicate => FieldSetPastePolicy::AdditionalWidgets,
    };
    Ok(FieldAction::PasteSet {
        page,
        origin: origin(bbox),
        set,
        policy: Box::new(policy),
    })
}

fn moved(r: Rect, dx: f64, dy: f64) -> Rect {
    Rect {
        llx: r.llx + dx,
        lly: r.lly + dy,
        urx: r.urx + dx,
        ury: r.ury + dy,
    }
}

/// The engine policy for pasting `clipped` as `mode`. A new field's name
/// avoids the document's names and `pending`.
fn policy_for(
    doc: &OpenDoc,
    clipped: &ClippedField,
    mode: PasteAs,
    pending: &[String],
) -> FieldPastePolicy {
    match mode {
        PasteAs::NewField => FieldPastePolicy::NewField {
            name: unique_name(doc, &clipped.name, pending),
            // `Carry` — reuse the source's `/TU`, which R105 accepts as an
            // explicit decision because it is the operator's own field rather
            // than an invented name. The engine refuses `Undecided` outright
            // and discloses the reuse, because two fields announcing themselves
            // identically to a screen reader is invisible to a sighted
            // operator.
            //
            // The alternative — opening a dialog on every Ctrl+V to ask — is
            // the interruption this whole gesture exists to avoid. Four boxes
            // down a column should be four keystrokes.
            tooltip: PasteTooltip::Carry,
            // A new field starts EMPTY, and this is the one place the shell
            // overrides "reproduce what was copied".
            //
            // A value is content, not a property. Copying the title-block box
            // called `Drawn By` to make one called `Checked By`, and having the
            // second arrive pre-filled with the first person's name, is a form
            // that is wrong on paper the moment it is printed. The engine's own
            // `field_defaults` excludes `/V` for the same reason.
            //
            // `/DV` travels **regardless** — the engine carries it whether or
            // not this is set, and it is right to: a default is the *reset
            // target*, not content, and dropping it makes Reset restore the
            // wrong thing silently.
            copy_value: false,
            // Actions DO travel. A copied field in a calculation chain that
            // arrives inert is a defect nothing on the page reveals, which is
            // the worst kind. `carries_actions` is disclosed before the press
            // and the engine discloses the `/CO` registration after it.
            copy_actions: true,
        },
        // Addressed by the SOURCE's name, which is what makes the two widgets
        // one field. The engine refuses with `FieldNotFound` when that name is
        // not in this document — a duplicate paste across documents is
        // meaningless and must not fall back to creating a field, because the
        // operator pressed a different key on purpose.
        PasteAs::Duplicate => FieldPastePolicy::AdditionalWidget {
            existing: clipped.name.clone(),
        },
    }
}

/// Whether any of the clipboard's fields brings a script, for the pre-press
/// sentence.
///
/// `None` when the clipboard holds no field. Split out so a status surface can
/// ask without knowing the clip's shape.
#[must_use]
pub fn carries_actions(host: Host, ctx: &egui::Context) -> Option<bool> {
    (host.read)(ctx).map(|all| all.fields.iter().any(|c| c.carries_actions))
}

/// Where the pasted box goes. See [`paste`]'s header for the two rules.
/// `d` is [`Host::offset_pt`].
fn placed_rect(
    source: Rect,
    from_page: usize,
    to_page: usize,
    target: Option<PagePt>,
    d: f64,
) -> Rect {
    // **The pointer wins where there is one** — `OPERATOR_REQUESTS.md`
    // O73. The field keeps its size and is **centred** on the cursor, which is
    // the same rule `objectclip::clipboard` applies to a markup and to page
    // content: three paste kinds, one answer to *"where does it land"*.
    //
    // Size preserved rather than the rect being placed corner-first, because a
    // widget's extent is a property of the field the operator copied and
    // nothing about pointing at a spot asks for it to change.
    let (dx, dy) = match target {
        Some(t) => (
            t.x - (source.llx + source.urx) / 2.0,
            t.y - (source.lly + source.ury) / 2.0,
        ),
        // The two older rules, unchanged, as the fallback: a different page
        // lands in place so a field copied to sheet 12 is where it was on
        // sheet 1; the same page offsets so the copy is visible rather than
        // stacked invisibly on its original.
        None if from_page != to_page => return source,
        None => (d, -d),
    };
    Rect {
        llx: source.llx + dx,
        lly: source.lly + dy,
        urx: source.urx + dx,
        ury: source.ury + dy,
    }
}

/// A field name neither this document nor `pending` uses, derived from
/// `base` by the engine's default copy naming (`Text1` -> `Text2`).
fn unique_name(doc: &OpenDoc, base: &str, pending: &[String]) -> String {
    let view = doc.session.view();
    let mut taken: std::collections::BTreeSet<String> = pending.iter().cloned().collect();
    if let Some(form) = pdfcer_forms::forms::parse_acroform(&view) {
        taken.extend(form.fields.iter().map(|f| f.fully_qualified_name.clone()));
    }
    if !taken.contains(base) {
        return base.to_owned();
    }
    FieldCopyNaming::default().free_name(base, &taken)
}

/// Read every selected field into a clip, one per field with the primary
/// last, without touching the clipboard.
fn read_selected(doc: &OpenDoc) -> Result<Vec<ClippedField>, Refusal> {
    let mut all = doc.field_set.all(doc.selected_field.as_ref());
    if all.is_empty() {
        return Err(Refusal::NothingSelected);
    }
    // One clip per FIELD: a clip carries every widget, so two selected boxes
    // of one radio group are one copy. Each field's last box is kept, so the
    // primary stays last.
    let mut seen = std::collections::HashSet::new();
    all.reverse();
    all.retain(|f| seen.insert(f.field.clone()));
    all.reverse();
    all.iter().map(|f| read_one(doc, f)).collect()
}

/// Read one selected box's field into a clip.
fn read_one(
    doc: &OpenDoc,
    selected: &pdfcer_gui_base::opendoc::SelectedField,
) -> Result<ClippedField, Refusal> {
    // The rect comes from the widget the operator actually clicked, which the
    // clip does not know: a radio group's clip carries every widget, and the
    // paste is measured from where the pointer was.
    let view = doc.session.view();
    let form = pdfcer_forms::forms::parse_acroform(&view).ok_or(Refusal::Vanished)?;
    let field = form
        .fields_named(&selected.field)
        .next()
        .ok_or(Refusal::Vanished)?;
    let rect = field
        .widgets
        .get(selected.widget)
        .ok_or(Refusal::Vanished)?
        .rect
        .ok_or(Refusal::NoGeometry)?;

    let clip: FieldClip = doc
        .session
        .forms()
        .copy_field(&selected.field)
        .map_err(|e| Refusal::EngineRefused(e.to_string()))?;

    Ok(ClippedField {
        bytes: clip.to_bytes(),
        name: clip.source_name().to_owned(),
        page: selected.page,
        rect,
        widgets: clip.widget_count(),
        carries_actions: clip.carries_actions(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The offset rule, both halves, because they disagree on purpose.
    #[test]
    fn same_page_offsets_and_cross_page_lands_in_place() {
        let src = Rect {
            llx: 100.0,
            lly: 200.0,
            urx: 260.0,
            ury: 220.0,
        };
        let same = placed_rect(src, 3, 3, None, 10.0);
        assert!(
            (same.llx - 110.0).abs() < 1e-9 && (same.lly - 190.0).abs() < 1e-9,
            "a same-page paste must be displaced down and to the right so the copy is visible"
        );
        assert!(
            (same.urx - same.llx - (src.urx - src.llx)).abs() < 1e-9,
            "the displacement must not resize the box"
        );
        let cross = placed_rect(src, 3, 11, None, 10.0);
        assert_eq!(
            cross, src,
            "a cross-page paste must land at the ORIGINAL coordinates -- that is the whole reason for copying a title-block field to another sheet"
        );
    }

    /// **The pointer outranks both older rules, and keeps the size.**
    #[test]
    fn a_paste_with_a_target_centres_the_field_on_it_and_keeps_its_size() {
        let src = Rect {
            llx: 100.0,
            lly: 200.0,
            urx: 260.0,
            ury: 220.0,
        };
        let target = pdfcer_gui_foundation::pagespace::page_pt(500.0, 700.0);
        for (from, to, label) in [(3usize, 3usize, "same page"), (3, 11, "cross page")] {
            let out = placed_rect(src, from, to, Some(target), 10.0);
            let (cx, cy) = ((out.llx + out.urx) / 2.0, (out.lly + out.ury) / 2.0);
            assert!(
                (cx - 500.0).abs() < 1e-9 && (cy - 700.0).abs() < 1e-9,
                "{label}: the field must be CENTRED on the cursor, not cornered on it -- got ({cx}, {cy})"
            );
            assert!(
                (out.urx - out.llx - (src.urx - src.llx)).abs() < 1e-9
                    && (out.ury - out.lly - (src.ury - src.lly)).abs() < 1e-9,
                "{label}: pointing at a spot does not ask for the field to be resized"
            );
        }
    }

    fn clipped(name: &str, llx: f64, lly: f64) -> ClippedField {
        ClippedField {
            bytes: Vec::new(),
            name: name.to_owned(),
            page: 0,
            rect: Rect {
                llx,
                lly,
                urx: llx + 50.0,
                ury: lly + 20.0,
            },
            widgets: 1,
            carries_actions: false,
        }
    }

    /// Two copies of one field pasted in one batch get two different names;
    /// the engine refuses a taken name, so a repeat would lose a field.
    #[test]
    fn a_batch_of_new_fields_never_repeats_a_name() {
        let doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture("all-field-kinds.pdf");
        let all = [
            clipped("TextOne", 10.0, 10.0),
            clipped("TextOne", 10.0, 40.0),
        ];
        let names: Vec<String> = items(&doc, &all, PasteAs::NewField, |_| (0, 0.0, 0.0))
            .into_iter()
            .map(|i| match *i.policy {
                FieldPastePolicy::NewField { name, .. } => name,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(names, ["TextOne2", "TextOne3"]);
    }

    /// The set moves as one: its bounding box is centred on the pointer, and
    /// the engine moves every member by the same displacement.
    #[test]
    fn several_fields_paste_as_one_set_centred_on_the_pointer() {
        let doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture("all-field-kinds.pdf");
        let names = ["TextOne".to_owned(), "CheckOne".to_owned()];
        let all: Vec<ClippedField> = names.iter().map(|n| clipped(n, 0.0, 0.0)).collect();
        let set = copy_set(&doc, &all).expect("copy");
        let bbox = FieldClipSet::from_bytes(&set)
            .expect("read")
            .bbox()
            .expect("a box");
        let target = Some(pdfcer_gui_foundation::pagespace::page_pt(500.0, 500.0));
        let action = paste_set(0, set, PasteAs::NewField, |b| {
            let at = placed_rect(b, 0, 0, target, 10.0);
            (at.llx, at.lly)
        })
        .expect("a paste");
        let FieldAction::PasteSet { origin, .. } = action else {
            panic!("not a set paste");
        };
        let w = bbox.urx - bbox.llx;
        let h = bbox.ury - bbox.lly;
        assert!((origin.0 + w / 2.0 - 500.0).abs() < 1e-6, "{origin:?}");
        assert!((origin.1 + h / 2.0 - 500.0).abs() < 1e-6, "{origin:?}");
    }
}
