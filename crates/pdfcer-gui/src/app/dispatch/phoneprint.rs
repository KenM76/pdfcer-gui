//! The Android print service's refusals, reported after the Print window
//! handed it a job (`dialogs::print::handed`).

use pdfcer_gui_printlayout::text::print as s;

use crate::app::actions::record_note;
use crate::app::state::Status;

/// Puts a print that showed no dialog on the status line. Called once per frame.
pub(crate) fn report_failure(status: &Status) {
    if let Some(reason) = crate::filedialog::take_print_failure() {
        let epoch = match status {
            Status::Open(doc) => doc.edit_epoch,
            _ => 0,
        };
        record_note(epoch, s::phone_print_failed(&reason));
    }
}
