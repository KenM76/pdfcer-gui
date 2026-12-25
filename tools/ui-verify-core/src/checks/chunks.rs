//! What the canvas painter last said about a text block's chunk boxes, and the
//! names a chunk check aims and waits on. Read by the text, objects and
//! security families alike.

use crate::trace::Trace;

/// The mode whose canvas selects page content. Read refuses the click by
/// design, and a check that skipped this step would report the mode gate as a
/// selection defect.
pub const MODE: &str = "edit";

/// The page region, so a failure can say whether a sheet was drawn at all.
pub const PAGE_REGION: &str = "page"; // ui-text-exempt: a trace region name, never displayed

/// `canvas-chunks page=N drawn=N` — written when boxes were painted.
pub const DRAWN_EVENT: &str = "canvas-chunks"; // ui-text-exempt: a trace event name, never displayed

/// `canvas-chunks-declined reason=…` — written when none were.
pub const DECLINED_EVENT: &str = "canvas-chunks-declined"; // ui-text-exempt: a trace event name, never displayed

/// `canvas-selection … first=` — read only to tell *the click missed* from
/// *the boxes are broken* when the painter says nothing.
pub const SELECTION_EVENT: &str = "canvas-selection"; // ui-text-exempt: a trace event name, never displayed

/// How many chunks `fixtures/paragraph.pdf`'s one text object holds.
///
/// Six `Tm`-led `Tj` operators on six baselines 16 pt apart. An equality rather
/// than a floor, for the reason in the header.
pub const EXPECTED_CHUNKS: usize = 6;

/// What the painter last said about the chunk boxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// `canvas-chunks page=N drawn=N`.
    Drawn {
        /// The page it painted on.
        page: usize,
        /// How many boxes.
        count: usize,
    },
    /// `canvas-chunks-declined reason=…`, carrying a `canvas::chunks::Declined`.
    Declined(String),
}

impl std::fmt::Display for Verdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Drawn { page, count } => write!(f, "{DRAWN_EVENT} page={page} drawn={count}"),
            Self::Declined(reason) => write!(f, "{DECLINED_EVENT} reason={reason}"),
        }
    }
}

/// The newest of the two lines after `after`, or `None` if neither was written.
pub fn verdict(trace: &Trace, after: usize) -> Option<Verdict> {
    let drawn = trace.last_after(DRAWN_EVENT, after);
    let declined = trace.last_after(DECLINED_EVENT, after);
    let newest = match (drawn, declined) {
        (Some(d), Some(x)) if x.lineno > d.lineno => x,
        (Some(d), _) => d,
        (None, Some(x)) => x,
        (None, None) => return None,
    };
    if newest.event == DRAWN_EVENT {
        return Some(Verdict::Drawn {
            page: newest.get_usize("page").unwrap_or(usize::MAX),
            count: newest.get_usize("drawn").unwrap_or(0),
        });
    }
    Some(Verdict::Declined(
        newest.get("reason").unwrap_or("unstated").to_owned(),
    ))
}
