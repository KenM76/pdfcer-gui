//! # `host` — what the objects crate's windows ask of the application
//!
//! The canvas's placement state lives in `pdfcer-gui`, which this crate cannot
//! name. The application supplies the answer once, as a value of [`Host`].

/// The application's half of the Insert-image window.
#[derive(Clone, Copy)]
pub struct Host {
    /// Whether an image placement is pending on the canvas this frame. While
    /// it is, the Insert-image window draws nothing and stays open.
    pub image_placement_pending: fn(&egui::Context) -> bool,
}

impl std::fmt::Debug for Host {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Host").finish_non_exhaustive()
    }
}
