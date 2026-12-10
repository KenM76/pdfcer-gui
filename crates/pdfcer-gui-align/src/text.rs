//! Every string the user can see.

use pdfcer_align::{HandleSpot, Reference};

use crate::model::PanelView;

macro_rules! strings {
    ($($name:ident = $value:literal;)*) => { $(pub(crate) const $name: &str = $value;)* };
}

strings! {
    SECTION_LINE_UP = "Line up";
    SECTION_SPACE = "Space out";
    SECTION_UNTANGLE = "Untangle";
    SECTION_SWAP = "Swap & shuffle";
    SECTION_GRID = "Grid";
    SECTION_RING = "Ring";
    SECTION_POINTS = "Points";

    ACROSS = "Across";
    DOWN = "Down";
    BOTH = "Both";
    TEXT = "Text";
    MATCH_TO = "Match to";
    MATCH_TO_TIP = "What the others line up with. A single matched object stays put.";
    MATCH_SELECTION = "All selected together";
    MATCH_FIRST = "First picked";
    MATCH_LAST = "Last picked";
    MATCH_BIGGEST = "Largest";
    MATCH_SMALLEST = "Smallest";
    MATCH_PAGE = "The page";
    MATCH_DRAWING = "Everything on the page";
    AS_GROUP = "Move as one piece";
    AS_GROUP_TIP = "Move the objects together, keeping their arrangement.";
    HANDLES = "Show handles on the page";
    USE_GAP = "Use this gap";
    USE_GAP_TIP = "Leave exactly this much space. The first object stays put.";

    GAP_ACROSS = "Gap across";
    GAP_DOWN = "Gap down";
    SEPARATE = "Stop overlapping";
    EVEN_OUT = "Even out spacing";
    SWAP_PICKED = "Swap in picked order";
    SWAP_STACK = "Swap back to front";
    SWAP_CLOCK = "Swap clockwise";
    SHUFFLE = "Shuffle";
    SHUFFLE_ACROSS_TIP = "Let the shuffle move objects left and right.";
    SHUFFLE_DOWN_TIP = "Let the shuffle move objects up and down.";

    COLUMNS = "Columns";
    ROWS = "Rows";
    COUNT = "How many";
    ORDER = "Order";
    ORDER_SPATIAL = "As placed";
    ORDER_SELECTION = "As picked";
    ORDER_STACKING = "Back to front";
    FILL = "Fill";
    FILL_ROWS = "Across first";
    FILL_COLUMNS = "Down first";
    PLACE_IN_CELL = "Place in cell";
    SAME_WIDTHS = "Same column width";
    SAME_WIDTHS_TIP = "Make every column as wide as the widest object.";
    SAME_HEIGHTS = "Same row height";
    SAME_HEIGHTS_TIP = "Make every row as tall as the tallest object.";
    FIT = "Fill current area";
    FIT_TIP = "Spread the grid over the space the objects take up now.";
    SET_GAPS = "Set gaps";
    MAKE_GRID = "Make grid";

    RING_NUMBERS = "Type in a size";
    RING_ELLIPSE = "Use selected ellipse";
    CENTER_X = "Centre across";
    CENTER_Y = "Centre down";
    PAGE_CENTER = "Page centre";
    PAGE_CENTER_TIP = "Go back to the middle of the page.";
    AT_PAGE_CENTER = "The ring is already centred on the page.";
    WIDTH = "Width";
    HEIGHT = "Height";
    KEEP_ROUND = "Keep round";
    KEEP_ROUND_TIP = "Keep the width and height the same.";
    FULL_TURN = "All the way round";
    FULL_TURN_TIP = "Use the whole ring instead of part of it.";
    START = "Start";
    FROM = "From";
    TO = "To";
    ANGLE_TIP = "0 is the right-hand side; larger numbers go clockwise.";
    DEGREES = "°";
    POINT_ON_RING = "Point on ring";
    TEXT_START = "Text start";
    FOLLOW = "Turn to follow ring";
    FOLLOW_TIP = "Rotate each object so its top faces outward.";
    MAKE_RING = "Make ring";

    POINTS_WITH = "Put them level with";
    POINTS_MIDDLE = "Middle";
    POINTS_MIN = "Lowest value (left/top)";
    POINTS_MAX = "Highest value (right/bottom)";
    POINTS_LEVEL = "Same height";
    POINTS_PLUMB = "One upright line";
    POINTS_SPACE_X = "Even across";
    POINTS_SPACE_Y = "Even down";

    NEED_ONE = "Select an object first.";
    NEED_TWO = "Select at least two objects first.";
    NEED_THREE = "Select at least three objects first.";
    NEED_MATCH_OBJECT = "Choose an object under Match to, such as First picked.";
    NEED_OTHER_MATCH = "Choose something else under Match to first.";
    NEED_PAGE = "There is no page to match.";
    NEED_DRAWING = "There is nothing on the page to match.";
    NEED_TEXT = "Select text first.";
    NEED_TWO_TEXTS = "Select at least two pieces of text first.";
    NEED_THREE_TEXTS = "Select at least three pieces of text first.";
    NEED_DIRECTION = "Tick Across or Down first.";
    NEED_SIZE = "Give the ring a width or height first.";
    NEED_ELLIPSE = "Select one ellipse plus the objects to place on it.";
    CANNOT_TURN = "This selection can't be rotated.";
    NEED_TWO_POINTS = "Select at least two points first.";
    NEED_THREE_POINTS = "Select at least three points first.";

    TIP_AL_LEFT = "Line up left edges";
    TIP_AL_CENTER_X = "Line up centres, left to right";
    TIP_AL_RIGHT = "Line up right edges";
    TIP_AL_TOP = "Line up tops";
    TIP_AL_CENTER_Y = "Line up middles, up and down";
    TIP_AL_BOTTOM = "Line up bottoms";
    TIP_AL_CENTER = "Centre on each other";
    TIP_AL_BEFORE = "Put against the left side of the match";
    TIP_AL_AFTER = "Put against the right side of the match";
    TIP_AL_ABOVE = "Put on top of the match";
    TIP_AL_BELOW = "Put under the match";
    TIP_AL_BASELINE = "Sit text on one line";
    TIP_AL_TEXT_X = "Start text at the same place";
    TIP_SP_LEFT = "Even steps between left edges";
    TIP_SP_MID_X = "Even steps between centres, across";
    TIP_SP_RIGHT = "Even steps between right edges";
    TIP_SP_GAP_X = "Make gaps across equal";
    TIP_SP_TOP = "Even steps between tops";
    TIP_SP_MID_Y = "Even steps between centres, down";
    TIP_SP_BOTTOM = "Even steps between bottoms";
    TIP_SP_GAP_Y = "Make gaps down equal";
    TIP_SP_TEXT_X = "Even steps between text starts";
    TIP_SP_BASELINE = "Even steps between text lines";
    TIP_UN_SEPARATE = "Move things until nothing overlaps";
    TIP_UN_EVEN = "Nudge things so the spacing looks more even";
    TIP_SW_PICKED = "Each object takes the next one's place, in the order you picked them";
    TIP_SW_STACK = "Each object takes the place of the one in front of it";
    TIP_SW_CLOCK = "Each object takes the next one's place, going clockwise";
    TIP_SW_SHUFFLE = "Scatter at random inside the current area";
    TIP_GR_APPLY = "Arrange in rows and columns";
    TIP_RI_APPLY = "Arrange around a ring";
    TIP_PT_LEVEL = "Put points at the same height";
    TIP_PT_PLUMB = "Put points in one upright line";
    TIP_PT_SPACE_X = "Space points evenly across";
    TIP_PT_SPACE_Y = "Space points evenly down";
    TIP_HANDLES = "Show buttons around the selection for lining up by clicking";
}

/// Names of the nine places in a box, row by row.
pub(crate) const NINE_SPOTS: [&str; 9] = [
    "Top left",
    "Top middle",
    "Top right",
    "Middle left",
    "Centre",
    "Middle right",
    "Bottom left",
    "Bottom middle",
    "Bottom right",
];

/// The panel's first line.
pub(crate) fn headline(view: &PanelView) -> String {
    let (count, thing) = if view.point_mode {
        (view.points_selected, "point")
    } else {
        (view.selected, "object")
    };
    match count {
        0 if view.point_mode => "Select points to line up".to_owned(),
        0 => "Select something to line up".to_owned(),
        1 => format!("1 {thing} selected"),
        _ => format!("{count} {thing}s selected"),
    }
}

/// A disabled control's tooltip: what it does, then why it can't.
pub(crate) fn with_reason(tooltip: &str, reason: &str) -> String {
    format!("{tooltip}\n{reason}")
}

/// Name of a "Match to" choice.
pub(crate) const fn reference(r: Reference) -> &'static str {
    match r {
        Reference::Selection => MATCH_SELECTION,
        Reference::First => MATCH_FIRST,
        Reference::Last => MATCH_LAST,
        Reference::Biggest => MATCH_BIGGEST,
        Reference::Smallest => MATCH_SMALLEST,
        Reference::Page => MATCH_PAGE,
        Reference::Drawing => MATCH_DRAWING,
    }
}

/// What clicking and Shift-clicking a canvas handle does, for the status line.
///
/// `reference` is the panel's current "Match to" choice; when there is no
/// object to sit beside, the hint says the first selected one is used.
///
/// # Examples
///
/// ```
/// use pdfcer_gui_align::handle_hint;
/// use pdfcer_gui_align::pdfcer_align::{HandleSpot, Reference};
/// let hint = handle_hint(HandleSpot::Left, Reference::Page);
/// assert!(hint.starts_with("Click: line up left edges."));
/// assert!(hint.contains("first selected object"));
/// ```
pub fn handle_hint(spot: HandleSpot, reference: Reference) -> String {
    use HandleSpot as H;
    let (click, side) = match spot {
        H::Left => ("left edges", "to the left of"),
        H::Right => ("right edges", "to the right of"),
        H::Top => ("tops", "on top of"),
        H::Bottom => ("bottoms", "under"),
        H::TopLeft => ("top left corners", "diagonally off the top left of"),
        H::TopRight => ("top right corners", "diagonally off the top right of"),
        H::BottomLeft => ("bottom left corners", "diagonally off the bottom left of"),
        H::BottomRight => ("bottom right corners", "diagonally off the bottom right of"),
        H::Center => {
            return "Click: centre on each other. Shift-click: centre left to right only."
                .to_owned();
        }
    };
    let target = if reference.is_item() {
        "the match"
    } else {
        "the first selected object"
    };
    format!("Click: line up {click}. Shift-click: put {side} {target}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headlines() {
        let mut view = PanelView::default();
        assert_eq!(headline(&view), "Select something to line up");
        view.selected = 1;
        assert_eq!(headline(&view), "1 object selected");
        view.selected = 3;
        assert_eq!(headline(&view), "3 objects selected");
        view.point_mode = true;
        view.points_selected = 4;
        assert_eq!(headline(&view), "4 points selected");
    }

    #[test]
    fn hints_differ_per_handle() {
        let hints: std::collections::BTreeSet<_> = HandleSpot::ALL
            .iter()
            .map(|s| handle_hint(*s, Reference::First))
            .collect();
        assert_eq!(hints.len(), 9);
        assert!(hints.iter().all(|h| !h.contains("first selected")));
    }
}
