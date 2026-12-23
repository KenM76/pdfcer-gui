//! # `dialogs::ocrhost` — the app's half of Recognise text's word-list picker
//!
//! The scripted answer and the native picker, handed to
//! `pdfcer_gui_ocrdialog`, whose window cannot reach them.

use std::path::PathBuf;

use crate::app::files::{self, Picked};
use pdfcer_gui_ocrdialog::host::Host;

pub(super) const HOST: Host = Host {
    words_answered: || files::answered(DIAG_WORDS_PATH),
    pick_words,
};

fn pick_words() -> Option<PathBuf> {
    match pick_word_list() {
        Picked::Path(path) => Some(path),
        Picked::Cancelled | Picked::Unavailable => None,
    }
}

/// Answers the word-file picker in driven runs.
const DIAG_WORDS_PATH: &str = "PDFCER_DIAG_WORDS_PATH"; // ui-text-exempt: an environment variable name

/// Ask for a word file: the diagnostic seam when set, else the native dialog.
fn pick_word_list() -> Picked {
    let (answer, source) = match files::seeded(DIAG_WORDS_PATH) {
        Some(answer) => (answer, "env"), // ui-text-exempt: trace token
        None => (
            crate::filedialog::FileDialog::new()
                .set_title(crate::text::ocr::add_word_file())
                .add_filter(crate::text::files::filter_text(), &["txt"])
                .add_filter(crate::text::files::filter_all(), &["*"])
                .pick_file()
                .map_or(Picked::Cancelled, Picked::Path),
            "native", // ui-text-exempt: trace token
        ),
    };
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("ocr-words-picked source={source} answer={answer:?}")
    });
    answer
}

#[cfg(test)]
mod tests {
    use pdfcer_gui_ocrdialog::dialogs::ocr::MANAGER_COMMAND;

    /// The no-engine button raises the command the ribbon registers.
    #[test]
    fn the_manager_button_raises_a_registered_command() {
        let mut registry = egui_shell::commands::CommandRegistry::new();
        crate::shell::commands::register(&mut registry);
        assert!(
            registry.get(MANAGER_COMMAND).is_some(),
            "`{MANAGER_COMMAND}` is not registered, so the button would do nothing"
        );
    }
}
