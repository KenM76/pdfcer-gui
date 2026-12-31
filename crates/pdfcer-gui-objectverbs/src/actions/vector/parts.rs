//! The verbs on part of one object: delete a selection, form parts, a
//! subpath, a text line or a node, and move a node, handle or subpath.

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_foundation::foldeach::{OnRefusal, each};
use pdfcer_session::kind::CommandKind;

use super::{VectorAction, inform_delete};
use crate::actions::Host;

/// **How many objects the page has, and how many parts one of them has** —
/// read once, for the trace line the three part-deletes write.
fn census(
    doc: &OpenDoc,
    object: usize,
    parts: impl Fn(&pdfcer_gui_base::objectprovider::ObjectModelProvider, usize) -> usize,
) -> (usize, usize) {
    doc.page_objects().map_or((0, 0), |provider| {
        (
            provider.page_objects().objects.len(),
            parts(&provider, object),
        )
    })
}

/// Write the census line for one part-delete.
///
/// `unit` is the operator's word for what was counted — `lines`, `runs`,
/// `points` — so a reader of the trace does not have to know which verb wrote
/// it to know what the number means. It reaches the diagnostic channel only;
/// `check-ui-strings.sh`'s exemption is on the literal below.
fn trace_part_delete(
    label: &'static str,
    unit: &'static str,
    page: usize,
    object: usize,
    part: usize,
    before: (usize, usize),
    after: (usize, usize),
) {
    pdfcer_gui_base::diag::trace(move || {
        // ui-text-exempt: diagnostic trace, never displayed in the UI.
        //
        // trace-name-exempt is NOT needed: every label here carries the
        // `-applied` suffix the naming convention requires, so none of them
        // collides with the funnel's bare `delete-subpath` / `delete-text-run`
        // / `delete-node`.
        format!(
            "{label} page={page} object={object} part={part} \
             objects_before={} objects_after={} {unit}_before={} {unit}_after={}",
            before.0, after.0, before.1, after.1,
        )
    });
}

/// The deletes. Each part-delete writes a census line under an `-applied`
/// label: the funnel writes the bare label, and a line sharing its first token
/// would be the one a driven check's `Trace::last` returns.
pub(super) fn delete(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    match action {
        VectorAction::DeleteSelection { page, objects } if !objects.is_empty() => {
            crate::actions::deleteparts::hold_erased(host, doc, &objects);
            host.edit
                .run_on_page(doc, "delete-objects", page, objects.len(), |session| {
                    session.objects_mut().delete_objects(page, &objects)
                });
        }
        VectorAction::DeleteParts {
            page,
            objects,
            leaves,
        } => crate::actions::deleteparts::apply(
            host,
            doc,
            // `delete-leaves-in-form` for parts alone: `form_leaf_move` reads it.
            if objects.is_empty() {
                "delete-leaves-in-form"
            } else {
                "delete-parts"
            },
            page,
            &objects,
            &leaves,
        ),
        a => delete_part(host, doc, a),
    }
}

/// A subpath, text line or node, of a page object or a form part.
fn delete_part(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    match action {
        VectorAction::DeleteSubpath {
            page,
            object,
            subpath,
        } => {
            let before = census(doc, object, |p, o| p.subpath_count(o));
            host.edit
                .run_on_page(doc, "delete-subpath", page, 1, |session| {
                    session
                        .objects_mut()
                        .nodes()
                        .delete_subpath(page, object, subpath)
                });
            let after = census(doc, object, |p, o| p.subpath_count(o));
            trace_part_delete(
                "delete-subpath-applied",
                "lines",
                page,
                object,
                subpath,
                before,
                after,
            );
        }
        VectorAction::DeleteTextLine { page, object, line } => {
            delete_text_line(host, doc, page, object, line);
        }
        VectorAction::DeleteNode { page, object, node } => {
            let before = census(doc, object, |p, o| p.object_node_points(o).len());
            host.edit
                .run_on_page(doc, "delete-node", page, 1, |session| {
                    session
                        .objects_mut()
                        .nodes()
                        .delete_node(page, object, node)
                });
            let after = census(doc, object, |p, o| p.object_node_points(o).len());
            trace_part_delete(
                "delete-node-applied",
                "points",
                page,
                object,
                node,
                before,
                after,
            );
        }
        VectorAction::DeleteSubpathInForm {
            page,
            leaf,
            subpath,
        } => inform_delete::subpath(host, doc, page, leaf, subpath),
        VectorAction::DeleteTextLineInForm { page, leaf, line } => {
            inform_delete::text_line(host, doc, page, leaf, line);
        }
        VectorAction::DeleteNodeInForm { page, leaf, node } => {
            inform_delete::node(host, doc, page, leaf, node);
        }
        _ => {}
    }
}

/// Delete every run of one text line as one command.
///
/// The run range is read before the edit opens; `None` means the line index
/// out-ran the decomposition (a stale selection), which does nothing and
/// earns no sentence.
fn delete_text_line(host: &Host, doc: &mut OpenDoc, page: usize, object: usize, line: usize) {
    let Some(runs) = doc
        .page_objects()
        .and_then(|provider| provider.text_line_runs(object, line))
    else {
        return;
    };
    let pieces = runs.len();
    let before = census(doc, object, |p, o| p.text_line_count(o));
    host.edit
        .run_on_page(doc, "delete-text-line", page, pieces, |session| {
            // DESCENDING: deleting a run excises its bytes, so removing an earlier
            // run would shift every later one in the same object.
            let done = each(
                session,
                runs.clone().rev(),
                OnRefusal::Stop,
                |session, run| {
                    session
                        .text_mut()
                        .delete_text_run(page, object, run)
                        .map(Some)
                },
            );
            if let Some(e) = done.failure {
                return Err(e);
            }
            let mut said = done.told;
            (host.edit.fold_or_say)(session, pieces, CommandKind::DeleteTextRun, &mut said);
            Ok(said)
        });
    let after = census(doc, object, |p, o| p.text_line_count(o));
    trace_part_delete(
        "delete-text-line-applied",
        "text-lines",
        page,
        object,
        line,
        before,
        after,
    );
}

/// Node, handle and subpath moves, on a page object or a form part. A
/// multi-node move is ONE call, so a resize is one command and one undo
/// entry; its operand count is the number of nodes. A handle move answers
/// with sentences, empty unless a `v`/`y` segment had to be re-spelled as
/// `c`; the funnel surfaces them.
pub(super) fn reshape(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    let e = host.edit;
    match action {
        VectorAction::MoveSubpath {
            page,
            object,
            subpath,
            dx,
            dy,
        } => e.run_on_page(doc, "move-subpath", page, 1, |session| {
            session
                .objects_mut()
                .nodes()
                .move_subpath(page, object, subpath, dx, dy)
        }),
        VectorAction::MoveNode {
            page,
            object,
            node,
            to,
        } => e.run_on_page(doc, "move-node", page, 1, |session| {
            session
                .objects_mut()
                .nodes()
                .move_node(page, object, node, to)
        }),
        VectorAction::MoveHandle {
            page,
            object,
            node,
            handle,
            to,
        } => e.run_on_page(doc, "move-handle", page, 1, |session| {
            session
                .objects_mut()
                .nodes()
                .move_handle(page, object, node, handle, to)
        }),
        VectorAction::MoveNodes {
            page,
            object,
            moves,
        } => e.run_on_page(doc, "move-nodes", page, moves.len(), |session| {
            session
                .objects_mut()
                .nodes()
                .move_nodes(page, object, &moves)
        }),
        a => reshape_in_form(host, doc, a),
    }
}

/// The same moves on a part of a placed drawing; each answers with the
/// engine's disclosures.
fn reshape_in_form(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    let e = host.edit;
    match action {
        VectorAction::MoveHandleInForm {
            page,
            leaf,
            node,
            handle,
            to,
        } => e.run_on_page(doc, "move-handle-in-form", page, 1, |session| {
            session
                .objects_mut()
                .nodes()
                .move_handle_in_form(page, leaf, node, handle, to)
                .map(|o| o.disclosures)
        }),
        VectorAction::MoveSubpathInForm {
            page,
            leaf,
            subpath,
            dx,
            dy,
        } => e.run_on_page(doc, "move-subpath-in-form", page, 1, |session| {
            session
                .objects_mut()
                .nodes()
                .move_subpath_in_form(page, leaf, subpath, dx, dy)
                .map(|o| o.disclosures)
        }),
        VectorAction::MoveNodeInForm {
            page,
            leaf,
            node,
            to,
        } => e.run_on_page(doc, "move-node-in-form", page, 1, |session| {
            session
                .objects_mut()
                .nodes()
                .move_node_in_form(page, leaf, node, to)
                .map(|o| o.disclosures)
        }),
        VectorAction::MoveNodesInForm { page, leaf, moves } => {
            e.run_on_page(doc, "move-nodes-in-form", page, moves.len(), |session| {
                session
                    .objects_mut()
                    .nodes()
                    .move_nodes_in_form(page, leaf, &moves)
                    .map(|o| o.disclosures)
            });
        }
        _ => {}
    }
}
