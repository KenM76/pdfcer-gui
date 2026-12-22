//! # `panels::objects` — the Objects panel, re-exported from `pdfcer-gui-objects`

pub use pdfcer_gui_objects::*;

/// Fixtures, for the tests in this module tree.
#[cfg(test)]
pub(crate) mod test_support {
    use std::path::PathBuf;

    /// Resolve a fixture under the **engine's** synthetic fixture tree.
    pub fn engine_fixture(rel: &str) -> PathBuf {
        // BOTH spellings of the engine's directory are tried, newest first,
        // and that is the temporary rename shim reaching one more place.
        //
        // This project renamed to `pdfcer` before the engine did, so the engine
        // tree is still the pre-rename one — `Cargo.toml`'s `package = ...`
        // keys carry the same bridge. A single hard-coded sibling name pointed
        // at a directory that does not exist yet, and **every fixture-backed
        // test in this crate failed at once**.
        //
        // ⇒ When the engine's rename lands the first candidate resolves and the
        // second becomes dead. `tools/gates/check-engine-rename-shim.sh` fails
        // the build at that moment and names the places to clean up; this is
        // one of them.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let candidates = [
            "../../../pdfcer/fixtures/synthetic",
            // old-name-exempt: the engine's pre-rename tree, which is the one
            // that exists today. Removed with the shim.
            "../../../pdfce/fixtures/synthetic", // old-name-exempt: the engine tree that exists today
        ];
        let path = candidates
            .iter()
            .map(|engine| root.join(engine).join(rel))
            .find(|p| p.exists())
            .unwrap_or_else(|| root.join(candidates[0]).join(rel));
        assert!(
            path.exists(),
            "the engine fixture {rel} is missing at {}. This crate builds against \
             the engine tree by path, so if it compiled, the tree is there — check \
             the fixture's name rather than the path.",
            path.display()
        );
        path
    }
}
