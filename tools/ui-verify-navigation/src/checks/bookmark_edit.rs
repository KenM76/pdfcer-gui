//! `a_bookmark_can_be_renamed_and_removed` — **the panel that could only ever
//! create.**
//!
//! Design and rationale: `docs/modules/ui-verify-navigation/checks/bookmark_edit.md`.

use crate::checks::driving::{
    self, SHELL_DIAG_ENV, click_mode_segment, declared, declared_names, list,
};
use crate::checks::{Check, CheckContext};
use crate::error::{Error, Result};
use crate::input::Click;
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};
use crate::report::CheckReport;
use crate::trace::TraceLine;

/// The mode the Bookmarks panel is **authored** in.
const MODE: &str = "review";

/// Off the desktop, so the check runs while the operator uses the machine.
const OFFSCREEN: &str = "-4200,-4200,1400,900";
/// Supplied at launch. **Nothing**, deliberately.
///
const INVOKE: &str = "";
/// The title box on the authoring row.
const TITLE_BOX: &str = "bookmarks.new_title";
/// The Add button.
const ADD_BUTTON: &str = "bookmarks.add";
/// The rename field on the Selected bookmark block.
const RENAME_BOX: &str = "bookmarks.rename";
/// The Remove button on the Selected bookmark block.
const DELETE_BUTTON: &str = "bookmarks.delete";
/// The panel's per-frame census. Traced at the TOP of the body, before any row,
/// so `bookmark_move` can use it as the frame separator.
pub const CENSUS: &str = "bookmarks-panel";
/// The dock body the rows are drawn inside — the bound a clickable row must sit
/// within. See the row-picking comment in [`drive`].
const PANEL_BODY: &str = "dock.body.view.panel_bookmarks";
/// **One line per outline row drawn, carrying that row's own rectangle.**
const ROW: &str = "bookmark-row";
/// The panel's line for a rename press.
const RENAME_PRESSED: &str = "bookmark-rename";
/// The panel's line for a delete press, carrying the subtree size it promised.
const DELETE_PRESSED: &str = "bookmark-delete";
/// The funnel's line for the rename verb.
const RENAMED: &str = "rename-bookmark";
/// The funnel's line for the delete verb.
const DELETED: &str = "delete-bookmark";
/// `TITLE`, the name the bookmark is authored with — five keystrokes, matching
/// `bookmark_can_be_written` so a reader comparing the two traces sees the same
/// word.
const TITLE: &str = "TITLE";
/// `DETAIL`, the name it is renamed to — a DIFFERENT LENGTH, deliberately.
const RENAME: &str = "DETAIL";

/// See the module documentation.
pub struct ABookmarkCanBeRenamedAndRemoved;

impl Check for ABookmarkCanBeRenamedAndRemoved {
    fn name(&self) -> &'static str {
        "a_bookmark_can_be_renamed_and_removed"
    }

    fn defect(&self) -> &'static str {
        "the Bookmarks panel can create a bookmark and cannot change one — no rename, no delete — \
         so a title typed wrongly is permanent and a bookmark added to the wrong parent can only \
         be lived with"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| drive(ctx, report))
    }
}

/// The `bookmarks-panel` line's item count, or `None` if the panel did not draw.
pub fn census(session: &Session) -> Result<Option<usize>> {
    Ok(session
        .trace()?
        .last(CENSUS)
        .and_then(|line| line.get_usize("items")))
}

/// Run the sequence. `Err` is SKIP, `Ok(Some(_))` is FAIL, `Ok(None)` is a pass.
fn drive(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let (session, ui_rect, pointer) = launch(ctx, report)?;
    let after_add = author(report, &session, &pointer, ui_rect)?;
    let row = find_row(&session, ui_rect, after_add)?;
    if let Some(fail) = rename(report, &session, &pointer, ui_rect, &row, after_add)? {
        return Ok(Some(fail));
    }
    if let Some(fail) = renamed_in_place(report, &session)? {
        return Ok(Some(fail));
    }
    remove(report, &session, &pointer, ui_rect, after_add)
}

/// Launches in Edit with the Bookmarks panel open.
fn launch<'a>(
    ctx: &'a CheckContext,
    report: &mut CheckReport,
) -> Result<(Session, &'a str, ScriptedPointer)> {
    let exe = crate::checks::shared::resolve_exe(ctx)?;
    let pdf = ctx
        .pdf
        .clone()
        .ok_or_else(|| Error::new("no fixture document. Pass --pdf."))?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let ui_rect = ctx
        .profile
        .vocab
        .ui_rect_event
        .ok_or_else(|| Error::new("the profile declares no ui-rect trace event."))?;

    let mut spec = LaunchSpec::new(&exe, ctx.out("bookmark-edit.trace.txt"));
    spec.pdf = Some(pdf);
    spec.env.push((
        ctx.profile.diag_env.0.to_owned(),
        ctx.profile.diag_env.1.to_owned(),
    ));
    spec.env
        .push((SHELL_DIAG_ENV.0.to_owned(), SHELL_DIAG_ENV.1.to_owned()));
    spec.env
        .push(("PDFCER_DIAG_INVOKE".to_owned(), INVOKE.to_owned()));
    spec.env
        .push((viewport_env.to_owned(), OFFSCREEN.to_owned()));
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = ScriptedPointer::attach(&mut spec, ctx.out("bookmark-edit.pointer.txt"))?;

    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    report.note(format!(
        "launched {} as pid {} with PDFCER_DIAG_INVOKE={INVOKE}",
        exe.display(),
        session.pid()
    ));
    session.settle(40);
    click_mode_segment(&session, &pointer, ui_rect, MODE)?;
    // The dock draws only the ACTIVE tab's body, and in this mode's default
    // layout Bookmarks shares a stack with Pages. See
    // [`crate::checks::driving::raise_dock_tab`].
    driving::raise_dock_tab(&session, &pointer, ui_rect, "view.panel_bookmarks")?;
    // The authoring row is in the panel's footer, collapsed until opened.
    crate::checks::driving::open_footer(&session, &pointer, ui_rect, "bookmarks.tools")?;
    Ok((session, ui_rect, pointer))
}

/// Authors the bookmark this check then edits, and returns the census after it.
fn author(
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &str,
) -> Result<usize> {
    // --- A: author the bookmark this check then edits -----------------------
    let trace = session.trace()?;
    let Some(title_box) = declared(&trace, ui_rect, TITLE_BOX) else {
        return Err(Error::new(format!(
            "no `{TITLE_BOX}` region, so the authoring row is not on screen and there is nothing \
             to set up with. `bookmark_can_be_written` owns that surface; SKIPPED rather than \
             failed, because this check is about renaming. Regions beginning `bookmarks`: {}.",
            list(&declared_names(&trace, ui_rect, "bookmarks"))
        )));
    };
    let title_box =
        driving::bring_into_body(session, pointer, ui_rect, PANEL_BODY, TITLE_BOX, 12, report)?
            .unwrap_or(title_box);
    pointer.click_rect(session, title_box)?;
    session.settle(8);
    pointer.type_text(session, None, TITLE)?;
    session.settle(8);
    let add = declared(&session.trace()?, ui_rect, ADD_BUTTON)
        .ok_or_else(|| Error::new(format!("no `{ADD_BUTTON}` region to press.")))?;
    let add = driving::bring_into_body(
        session, pointer, ui_rect, PANEL_BODY, ADD_BUTTON, 12, report,
    )?
    .unwrap_or(add);
    pointer.click_rect(session, add)?;
    session.settle(20);

    let Some(after_add) = census(session)? else {
        return Err(Error::new(format!(
            "the panel traced no `{CENSUS}` line, so it is not reading the outline and nothing \
             below can be measured."
        )));
    };
    if after_add == 0 {
        return Err(Error::new(format!(
            "the setup did not author a bookmark — `{CENSUS} items=0` after pressing Add. That is \
             `bookmark_can_be_written`'s subject, not this one. SKIPPED. Trace: {}.",
            session.trace_path().display()
        )));
    }
    report.note(format!("set-up: the outline holds {after_add} item(s)"));
    Ok(after_add)
}

/// Finds the authored row.
fn find_row(session: &Session, ui_rect: &str, after_add: usize) -> Result<TraceLine> {
    // --- B: click the row, then rename it -----------------------------------
    //
    // The rename block appears only once a row is SELECTED, and the click
    // that selects it is the same click that navigates — the panel's own
    // decision, because a bookmark click means "take me there" first and always.
    // So there is no separate select gesture to drive: the row is the control.
    //
    let trace = session.trace()?;
    // A row that is ON SCREEN, not merely the last one traced.
    //
    // `bookmark-row` is a diagnostic line, not a `ui_rect`: the panel writes one
    // per row per frame **whether or not the row is inside the visible scroll
    // area**, because the listing has to be provable from a trace without
    // anybody clicking. So `.last()` answers with the BOTTOM row of the last
    // frame — and on the operator's own drawing that is row 124 of 124, at
    // y=3767 in a panel whose body ends at y=766.
    //
    // Measured, not reasoned: the failing run clicked **three thousand points
    // below the panel**, off the window entirely, and then reported that the
    // Selected-bookmark block never appeared. The panel was right; the aim was
    // three metres low.
    //
    // ⇒ The general form, and this suite has now met it twice: **a trace line
    // written for every item is not a list of the items you can click.** The
    // `ui-rect` census answers *what is on screen*; a per-item diagnostic
    // answers *what was computed*. Aiming with the second is aiming at
    // something that may not be there.
    let body = declared(&trace, ui_rect, PANEL_BODY);
    let visible_row = |line: &crate::trace::TraceLine| {
        let Some(rect) = line.get_rect("rect") else {
            return false;
        };
        body.is_none_or(|body| rect.min.y >= body.min.y && rect.max.y <= body.max.y)
    };
    // The LAST visible one: the trace holds every frame, so later lines describe
    // the arrangement the click is about to land in.
    let row = trace.events(ROW).filter(|line| visible_row(line)).last();
    let Some(row) = row else {
        return Err(Error::new(format!(
            "the panel counted {after_add} item(s) and traced no `{ROW}` line, so the outline \
             was read and no row was drawn. There is nothing to click and therefore nothing to \
             select, which is `bookmark_can_be_written`'s surface rather than this one's. \
             SKIPPED. Trace: {}.",
            session.trace_path().display()
        )));
    };
    // A row whose destination pdfcer could not resolve is drawn DISABLED, and
    // a disabled `Button` never reports a click — so it can never be selected
    // and the rename block can never appear for it. That is correct behaviour
    // and it would read here as the defect, so it is a SKIP with the reason.
    if row.get("enabled") != Some("true") {
        return Err(Error::new(format!(
            "the only bookmark row is DISABLED: `{}`. A row is enabled only when its \
             destination resolves to a page, and a disabled `egui::Button` reports no click — \
             so no click can select it and the Selected-bookmark block cannot appear. The \
             bookmark this check authors carries the current page, so reaching this means the \
             add row wrote no destination. SKIPPED: that is `bookmark_can_be_written`'s \
             subject.",
            row.raw
        )));
    }
    Ok(row.clone())
}

/// Clicks the row and renames it.
fn rename(
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &str,
    row: &TraceLine,
    after_add: usize,
) -> Result<Option<String>> {
    let row_rect = row.get_rect("rect").ok_or_else(|| {
        Error::new(format!(
            "the `{ROW}` line carries no parsable `rect=`: `{}`. Without it there is no \
             coordinate for the row and the selection cannot be made.",
            row.raw
        ))
    })?;
    pointer.click_rect(session, row_rect)?;
    session.settle(20);

    let trace = session.trace()?;
    // THE CLICKED ROW MUST NOT MOVE. Selecting opens the per-bookmark
    // controls; they belong below the list, and anything that grows above it
    // slides the row out from under the pointer that just chose it.
    let clicked_id = row.get("id").map(str::to_owned);
    if let Some(moved) = trace
        .events(ROW)
        .filter(|l| l.get("id").map(str::to_owned) == clicked_id)
        .last()
        .and_then(|l| l.get_rect("rect"))
        .filter(|r| (r.min.y - row_rect.min.y).abs() > 1.0)
    {
        return Ok(Some(format!(
            "selecting a bookmark moved its row from y={:.1} to y={:.1}: something grew above the list in answer to the click.",
            row_rect.min.y, moved.min.y
        )));
    }
    report.note("the clicked row stayed where it was");
    let Some(rename_box) = declared(&trace, ui_rect, RENAME_BOX) else {
        let names = declared_names(&trace, ui_rect, "bookmarks");
        report.note(format!(
            "no `{RENAME_BOX}` after the row was clicked. Regions: {}",
            list(&names)
        ));
        return Ok(Some(format!(
            "THE SELECTED-BOOKMARK BLOCK NEVER APPEARED. A bookmark exists (`{CENSUS} \
             items={after_add}`) and the panel published no `{RENAME_BOX}` region. Look first at \
             whether clicking a row records the selection: the block is keyed on \
             `BookmarksUi`'s selected id, and the click that sets it is the same click that \
             navigates. Trace: {}.",
            session.trace_path().display()
        )));
    };

    // Select the whole field and type over it: the draft is seeded with the
    // existing name, so typing alone would append.
    let rename_box = driving::bring_into_body(
        session, pointer, ui_rect, PANEL_BODY, RENAME_BOX, 12, report,
    )?
    .unwrap_or(rename_box);
    pointer.click_rect(session, rename_box)?;
    session.settle(8);
    pointer.key(session, None, "A", Some("ctrl"))?;
    pointer.type_text(session, None, RENAME)?;
    session.settle(10);
    //
    // Enter rather than the button, and not by preference: the Rename button
    // publishes **no `ui_rect` region** — only the field does (`REGION_RENAME`)
    // and only the Remove does (`REGION_DELETE`) — so there is no coordinate to
    // aim at, and Enter is the one route a harness has. That module's own
    // header commits to the keystroke in as many words ("Enter commits …
    // checking only the button would make that keystroke do nothing"), which is
    // what makes it safe to pin a check to.
    pointer.key(session, None, "Enter", None)?;
    Ok(None)
}

/// The rename reached the engine and kept the row selected.
fn renamed_in_place(report: &mut CheckReport, session: &Session) -> Result<Option<String>> {
    session.settle(20);

    let trace = session.trace()?;
    let Some(pressed) = trace.events(RENAME_PRESSED).last() else {
        // The Rename button appears only when the typed name DIFFERS from the
        // current one, so its absence is two different faults and the check
        // says which it can rule out.
        return Ok(Some(format!(
            "typing a new name raised no `{RENAME_PRESSED}` line. The Rename control is drawn only \
             when the typed name differs from the current one and is non-empty, so suspect, in \
             order: the keystrokes not reaching the field (a chord with a dock panel open is not a \
             reliable primitive — see `scale_switch`), the draft not being written back, or Enter \
             not committing. Trace: {}.",
            session.trace_path().display()
        )));
    };
    report.note(format!("the panel raised the rename: `{}`", pressed.raw));
    // The oracle this module's header names and the code did not have. The
    // panel traces the LENGTH of the name and never its text, so the one thing
    // a trace can say about *which* name was committed is that it is not the
    // length of the one already there. A rename that raised the existing title
    // back at the document is a no-op wearing a success line, and every
    // assertion below — the funnel line, the unchanged count — holds for it.
    //
    // Asserted as "different from five", not as "exactly six": Ctrl+A is a
    // chord, this panel is a dock, and `scale_switch` measured a chord over a
    // dock arriving zero times in six. A failed select-all leaves
    // `TITLEDETAIL` — eleven characters, a name genuinely committed from
    // genuinely delivered keystrokes — and failing on that would be reporting
    // the harness as a defect in the panel.
    match pressed.get_usize("chars") {
        Some(n) if n != TITLE.len() => {
            report.note(format!(
                "★ the committed name is {n} character(s) long, against the {} it was authored \
                 with — so a different name reached the verb",
                TITLE.len()
            ));
        }
        Some(n) => {
            return Ok(Some(format!(
                "THE RENAME COMMITTED A NAME OF THE ORIGINAL LENGTH: `{}` reports chars={n}, and \
                 the bookmark was authored with {} character(s). The panel traces the length and \
                 never the text — a bookmark's name is the operator's own words about their \
                 drawing — so this is as close as the trace gets to 'the same name went back in', \
                 and that is a no-op wearing a success line: the funnel writes its line, the count \
                 does not move, and every assertion below this one passes.",
                pressed.raw,
                TITLE.len()
            )));
        }
        None => {
            return Ok(Some(format!(
                "the rename was raised and its line carries no readable `chars=`: `{}`. That \
                 field is the only evidence available for WHICH name was committed, so without \
                 it this check cannot tell a rename from a re-commit of the same title.",
                pressed.raw
            )));
        }
    }
    if trace.events(RENAMED).count() == 0 {
        return Ok(Some(format!(
            "the panel raised `{}` and no `{RENAMED}` line followed, so the action reached no \
             apply arm or `set_outline_title` refused. A refused `vector_edit` traces \
             `{RENAMED}-refused`; look for that first.",
            pressed.raw
        )));
    }
    Ok(None)
}

/// Removing it restores the census.
fn remove(
    report: &mut CheckReport,
    session: &Session,
    pointer: &ScriptedPointer,
    ui_rect: &str,
    after_add: usize,
) -> Result<Option<String>> {
    let after_rename = census(session)?.unwrap_or(0);
    if after_rename != after_add {
        return Ok(Some(format!(
            "THE RENAME ADDED A BOOKMARK INSTEAD OF CHANGING ONE: the outline went from \
             {after_add} to {after_rename}. Both verbs take a title and both go through \
             `vector_edit`, so a dispatch arm routed to the wrong one produces exactly this — a \
             document that looks right until somebody counts."
        )));
    }
    report.note(format!(
        "★ the outline still holds {after_rename} item(s) — a rename, not an add"
    ));

    // --- C: remove it -------------------------------------------------------
    let trace = session.trace()?;
    let delete = declared(&trace, ui_rect, DELETE_BUTTON).ok_or_else(|| {
        Error::new(format!(
            "no `{DELETE_BUTTON}` region on the Selected bookmark block. Regions beginning \
             `bookmarks`: {}.",
            list(&declared_names(&trace, ui_rect, "bookmarks"))
        ))
    })?;
    let delete = driving::bring_into_body(
        session,
        pointer,
        ui_rect,
        PANEL_BODY,
        DELETE_BUTTON,
        12,
        report,
    )?
    .unwrap_or(delete);
    pointer.click_rect(session, delete)?;
    session.settle(20);

    let trace = session.trace()?;
    let Some(pressed) = trace.events(DELETE_PRESSED).last() else {
        return Ok(Some(format!(
            "clicking Remove raised no `{DELETE_PRESSED}` line. Trace: {}.",
            session.trace_path().display()
        )));
    };
    let promised = pressed.get_usize("descendants");
    if trace.events(DELETED).count() == 0 {
        return Ok(Some(format!(
            "the panel raised `{}` and no `{DELETED}` line followed, so the verb was not reached \
             or the engine refused it.",
            pressed.raw
        )));
    }
    let after_delete = census(session)?.unwrap_or(usize::MAX);
    // EXACTLY, not "fewer". The engine's own account of this Pass records
    // three injected defects surviving a "shorter than before" assertion,
    // including one that emptied the list — which is also shorter.
    if after_delete != after_add - 1 {
        return Ok(Some(format!(
            "the outline went from {after_add} to {after_delete}, and removing one top-level \
             bookmark with no children must leave exactly {}. The panel promised \
             descendants={promised:?}. ★ A count that fell FURTHER than promised is the delete \
             taking a subtree it should not have; a count that did not move is the verb reaching \
             the document and changing nothing.",
            after_add - 1
        )));
    }
    report.note(format!(
        "★★ the outline went {after_add} → {after_delete}, with the panel promising \
         descendants={promised:?}"
    ));
    Ok(None)
}
