//! Small helpers many checks share: counting invocations and selection from
//! the trace, resolving the binary, and locating engine fixtures.

use crate::checks::driving::{INVOKE_EVENT, shell_trace};
use crate::error::{Error, Result};
use crate::launch::Session;

/// How many times the shell has reported command `id` invoked.
pub fn invokes(session: &Session, id: &str) -> Result<usize> {
    Ok(shell_trace(session)?
        .events(INVOKE_EVENT)
        .filter(|l| l.get("id") == Some(id))
        .count())
}

/// The selection size the last `canvas` line reported; 0 before any.
pub fn selection_count(session: &Session) -> Result<usize> {
    Ok(session
        .trace()?
        .events("canvas") // ui-text-exempt: a trace event name
        .last()
        .and_then(|l| l.get_usize("sel"))
        .unwrap_or(0))
}

/// The binary to drive, or an error saying how to name one.
pub fn resolve_exe(ctx: &crate::checks::CheckContext) -> Result<std::path::PathBuf> {
    ctx.resolve_exe().ok_or_else(|| {
        Error::new(format!(
            "no binary to drive. Pass --exe, or build the profile's default at {}.",
            ctx.profile.default_exe
        ))
    })
}

/// A fixture under the engine repository's synthetic corpus, if present.
pub fn engine_fixture(rel: &str) -> Option<std::path::PathBuf> {
    let path = std::path::Path::new("D:/Dev/pdfcer/fixtures/synthetic").join(rel);
    path.is_file().then_some(path)
}
