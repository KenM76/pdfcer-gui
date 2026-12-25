//! The clipboard and the canvas a paste or drop lands on: a guard that puts the
//! operator's clipboard back, an off-screen launch on a four-page document,
//! clipboard payload builders, and where a pasted picture landed.

use crate::checks::driving::SHELL_DIAG_ENV;
use crate::checks::{CheckContext, CheckReport};
use crate::coords::{CanvasMapping, DocPoint, WindowPoint};
use crate::error::{Error, Result};
use crate::input::scripted::ScriptedPointer;
use crate::launch::{LaunchSpec, Session};
use crate::sys;

pub const OFFSCREEN: &str = "-4200,-4200,1400,900";
pub const INVOKE: &str = "mode.edit";
pub const DOC: &str = "D:/Dev/pdfcer/fixtures/synthetic/pageops/four-pages.pdf";
pub const PASTED: &str = "clip-pasted";
/// How far a pasted picture's centre may sit from the pointer, in points.
pub const TOLERANCE_PT: f64 = 2.0;
/// 3780 pixels per metre is 96 per inch, so a pixel is three quarters of a point.
pub const PPM: u32 = 3780;
pub const FIRST: (f64, f64) = (200.0, 500.0);

/// The clipboard as it was before the check, put back afterwards unless
/// someone other than the check or the app wrote it in between.
pub struct ClipGuard {
    saved: Vec<(u32, Vec<u8>)>,
    last_ours: u32,
}

impl ClipGuard {
    pub fn take() -> Self {
        Self {
            saved: sys::snapshot(),
            last_ours: sys::clipboard_sequence(),
        }
    }

    /// Write `items`, or fail the step.
    pub fn set(&mut self, items: &[(u32, Vec<u8>)]) -> Result<()> {
        if !sys::set_clipboard(items) {
            return Err(Error::new("the harness could not write the clipboard."));
        }
        self.last_ours = sys::clipboard_sequence();
        Ok(())
    }

    /// Count the app's own write as ours.
    pub fn adopt(&mut self) {
        self.last_ours = sys::clipboard_sequence();
    }

    pub fn release(&self) -> String {
        if sys::clipboard_sequence() != self.last_ours {
            return "clipboard left alone: another program wrote it during the check".to_owned();
        }
        if sys::restore(&self.saved) {
            format!("clipboard restored ({} formats)", self.saved.len())
        } else {
            "clipboard NOT restored: it could not be opened".to_owned()
        }
    }
}

pub fn launch(
    ctx: &CheckContext,
    report: &mut CheckReport,
    stem: &str,
) -> Result<(Session, ScriptedPointer)> {
    let exe = ctx
        .resolve_exe()
        .ok_or_else(|| Error::new("no binary to drive. Pass --exe, or build the default."))?;
    let viewport_env = ctx.profile.viewport_env.ok_or_else(|| {
        Error::new("the profile has no viewport variable to place the window off the desktop.")
    })?;
    let doc = ctx.out(&format!("{stem}-source.pdf"));
    std::fs::copy(DOC, &doc).map_err(|e| Error::new(format!("copying {DOC}: {e}")))?;
    let mut spec = LaunchSpec::new(&exe, ctx.out(&format!("{stem}.trace.txt")));
    spec.pdf = Some(doc);
    for (k, v) in [
        (ctx.profile.diag_env.0, ctx.profile.diag_env.1),
        SHELL_DIAG_ENV,
        (viewport_env, OFFSCREEN),
        ("PDFCER_DIAG_INVOKE", INVOKE),
    ] {
        spec.env.push((k.to_owned(), v.to_owned()));
    }
    spec.place = false;
    spec.allow_stale = ctx.allow_stale;
    spec.source_root = ctx.source_root.clone();
    let pointer = ScriptedPointer::attach(&mut spec, ctx.out(&format!("{stem}.pointer.txt")))?;
    let session = Session::launch(&spec, ctx.profile.trace_prefix)?;
    report.artifact(session.trace_path().to_path_buf());
    report.artifact(pointer.path().to_path_buf());
    session.settle(45);
    Ok((session, pointer))
}

/// A `width`×`height` 32-bit `BI_BITFIELDS` bitmap at [`PPM`], opaque teal.
pub fn dib(width: u32, height: u32) -> Vec<u8> {
    let mut b = Vec::new();
    for v in [40u32, width, height] {
        b.extend(v.to_le_bytes());
    }
    b.extend(1u16.to_le_bytes());
    b.extend(32u16.to_le_bytes());
    for v in [3u32, width * height * 4, PPM, PPM, 0, 0] {
        b.extend(v.to_le_bytes());
    }
    for mask in [0x00FF_0000u32, 0x0000_FF00, 0x0000_00FF] {
        b.extend(mask.to_le_bytes());
    }
    for _ in 0..width * height {
        b.extend([0x80, 0x80, 0x00, 0xFF]);
    }
    b
}

pub fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

pub fn count(session: &Session, name: &str) -> Result<usize> {
    Ok(session.trace()?.events(name).count())
}

/// Where `p` on page 0 is in the window, measured from the latest frame.
pub fn at(ctx: &CheckContext, session: &Session, p: (f64, f64)) -> Result<WindowPoint> {
    let pdf = std::path::Path::new(DOC);
    let geom = crate::fixture::page_geometry(pdf)
        .ok_or_else(|| Error::new(format!("{DOC} has no page geometry the harness reads.")))?;
    let mapping = CanvasMapping::from_trace(&session.trace()?, &ctx.profile.vocab, geom, 0)?;
    mapping.doc_to_window(DocPoint::new(0, p.0, p.1))
}

/// A `clip-pasted` line's rectangle as `[llx, lly, urx, ury]`.
pub fn rect(line: &crate::trace::TraceLine) -> Option<[f64; 4]> {
    let field = |k| line.get(k).and_then(|v| v.parse::<f64>().ok());
    match (field("llx"), field("lly"), field("urx"), field("ury")) {
        (Some(a), Some(b), Some(c), Some(d)) => Some([a, b, c, d]),
        _ => None,
    }
}

/// A rectangle as `llx lly urx ury`.
pub fn show(r: [f64; 4]) -> String {
    format!("{:.2} {:.2} {:.2} {:.2}", r[0], r[1], r[2], r[3])
}

/// `r` is `size` points and centred within the tolerance of `p`.
pub fn lands(r: [f64; 4], p: (f64, f64), size: (f64, f64)) -> Option<String> {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    if (w - size.0).abs() > 0.5 || (h - size.1).abs() > 0.5 {
        return Some(format!(
            "the picture landed {w:.2}×{h:.2} pt, not {:.0}×{:.0} pt.",
            size.0, size.1
        ));
    }
    ((cx - p.0).abs() > TOLERANCE_PT || (cy - p.1).abs() > TOLERANCE_PT).then(|| {
        format!(
            "the picture is centred at ({cx:.2}, {cy:.2}), not at the pointer ({:.0}, {:.0}).",
            p.0, p.1
        )
    })
}
