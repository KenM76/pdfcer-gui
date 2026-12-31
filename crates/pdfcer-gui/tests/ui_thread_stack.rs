//! A deeply nested page copied on the interface thread must not overflow it.
//!
//! The copies run in a child process, on a thread with the interface thread's
//! real stack, because a stack overflow takes the whole process with it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use pdfcer_core::edit::EditSession;
use pdfcer_gui_base::clipboard::place::{DIAG_CLIPBOARD_DIR, copy_out};
use pdfcer_gui_base::clipboard::snapshot::copy_snapshot_as;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::snapshotbox::SnapshotBox;
use pdfcer_gui_prefs::prefs::snapshot::SnapshotForm;

/// Set in the child: which copy to make, then `declared` or `undeclared`.
const ROLE: &str = "PDFCER_TEST_UI_STACK";
/// Printed by the child once the copy came back.
const SURVIVED: &str = "the copy came back";
/// Form XObjects inside one another; far more than 1 MiB of stack can draw.
const LEVELS: usize = 2_000;

/// A one-page file whose page draws a chain of `LEVELS` nested forms.
fn nested_forms() -> Vec<u8> {
    let mut bodies = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 4 0 R \
         /Resources << /XObject << /F 5 0 R >> >> >>"
            .to_owned(),
        "<< /Length 5 >>\nstream\n/F Do\nendstream".to_owned(),
    ];
    for level in 0..LEVELS {
        let form = "/Type /XObject /Subtype /Form /BBox [0 0 200 200]";
        bodies.push(if level + 1 == LEVELS {
            format!("<< {form} /Length 17 >>\nstream\n20 20 90 90 re f \nendstream")
        } else {
            let next = level + 6;
            format!(
                "<< {form} /Resources << /XObject << /F {next} 0 R >> >> /Length 5 >>\n\
                 stream\n/F Do\nendstream"
            )
        });
    }
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in bodies.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{body}\nendobj\n", i + 1).bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", bodies.len() + 1).bytes());
    for at in offsets {
        out.extend(format!("{at:010} 00000 n \n").bytes());
    }
    let size = bodies.len() + 1;
    out.extend(
        format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").bytes(),
    );
    out
}

/// Opens the fixture and copies its page or a snapshot of it.
fn copy(what: &str, declared: bool) {
    let doc = pdfcer_model::document::Document::from_bytes(nested_forms()).expect("it parses");
    let pages = pdfcer_model::page_tree::pages(&doc).expect("a page tree");
    let mut doc = OpenDoc::new(PathBuf::from("nested.pdf"), EditSession::new(doc), pages);
    doc.snapshot = SnapshotBox::from_corners(0, (10.0, 10.0), (150.0, 150.0));
    if declared {
        pdfcer_gui::declare_ui_thread_stack();
    }
    if what == "page" {
        copy_out(&doc).map(drop).expect("a page copy");
    } else {
        copy_snapshot_as(&doc, SnapshotForm::Picture)
            .map(drop)
            .expect("a snapshot");
    }
}

/// The child's half: makes the copy named by [`ROLE`] and says it survived.
/// Does nothing in an ordinary run of the suite.
#[test]
fn child_copies_on_a_small_stack() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    let (what, declared) = role.split_once(' ').expect("two words");
    let (what, declared) = (what.to_owned(), declared == "declared");
    std::thread::Builder::new()
        .stack_size(pdfcer_gui::UI_THREAD_STACK)
        .spawn(move || copy(&what, declared))
        .expect("a thread")
        .join()
        .expect("the copy did not panic");
    println!("{SURVIVED}");
}

/// Runs the child for `what`, its clipboard formats going to `dir`.
fn child(what: &str, declared: &str, dir: &Path) -> Output {
    Command::new(std::env::current_exe().expect("this test's own path"))
        .args(["--exact", "child_copies_on_a_small_stack", "--nocapture"])
        .env(ROLE, format!("{what} {declared}"))
        .env(DIAG_CLIPBOARD_DIR, dir)
        .output()
        .expect("the child starts")
}

fn survived(out: &Output) -> bool {
    out.status.success() && String::from_utf8_lossy(&out.stdout).contains(SURVIVED)
}

/// **Copying a page of 2,000 nested forms, or a snapshot of it, leaves the
/// program running.** The control is the same copy with the stack undeclared,
/// which dies of a stack overflow and of nothing else.
#[test]
fn a_deeply_nested_page_can_be_copied_on_the_interface_thread() {
    let dir = std::env::temp_dir().join(format!("pdfcer-ui-stack-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    for what in ["page", "snapshot"] {
        let safe = child(what, "declared", &dir);
        assert!(
            survived(&safe),
            "{what}: {} {}",
            safe.status,
            String::from_utf8_lossy(&safe.stderr)
        );
        // Only where the interface thread has less than the engine assumes.
        if pdfcer_gui::UI_THREAD_STACK < pdfcer_render::ASSUMED_THREAD_STACK {
            let control = child(what, "undeclared", &dir);
            let said = String::from_utf8_lossy(&control.stderr).into_owned();
            assert!(!survived(&control), "{what}: nothing overflowed");
            assert!(said.contains("overflowed its stack"), "{what}: {said}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// [`pdfcer_gui::launch`] declares the stack before the window exists. Read
/// from the source, because `launch` cannot be called without a display.
#[test]
fn launch_declares_the_stack_before_it_opens_the_window() {
    let source = include_str!("../src/lib.rs");
    let launch = &source[source.find("pub fn launch(").expect("launch")..];
    let declared = launch.find("declare_ui_thread_stack();").expect("declared");
    assert!(declared < launch.find("eframe::run_native(").expect("run_native"));
}
