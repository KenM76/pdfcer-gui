//! # `markupband::current` — which mark the band acts on, and what it says now
//!
//! Which controls are offered is the engine's answer
//! ([`MarkupStyleSupport`]), never this module's; the values are read off the
//! mark's own dictionary, unsaved edits included.

use pdfcer_annot::markup_note::MarkupStyleSupport;
use pdfcer_forms::annot_author::{Color, LineEnding, MarkupSpec, spec_from_dict};
use pdfcer_gui_annots::markup::linestyle::{self, DashReading};
use pdfcer_gui_base::annotkind::AnnotKind;
use pdfcer_gui_base::annotselection::AnnotTarget;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::ribbon as r;
use pdfcer_model::graph::ObjectGraph;
use pdfcer_model::object::{ObjId, Object};

/// What these controls have to act on, and — when they have nothing — why.
pub(super) enum Operand {
    /// A markup annotation this mode may restyle, and what it currently says.
    Ready(AnnotTarget, Current),
    /// The document says the user interface may not change this annotation's
    /// properties (§12.5.3 Table 165 bit 8), and the engine refuses to.
    Locked,
    /// No markup selected: reached through a frame's lag, or a chord bound to
    /// one of the band's commands.
    Absent,
}

/// The annotation these controls would act on, read fresh from the session.
pub(super) fn resolved(doc: Option<&OpenDoc>) -> Operand {
    let Some(doc) = doc else {
        return Operand::Absent;
    };
    let Some(selection) = doc.selection.annot() else {
        return Operand::Absent;
    };
    match selection.target.kind {
        // A link has no markup style; `set_markup_style` refuses it.
        AnnotKind::Markup if selection.target.subtype == "Link" => return Operand::Absent,
        AnnotKind::Markup => {}
        // A ce dimension's style is `set_dimension_style`'s to change.
        AnnotKind::CeDimension => return Operand::Absent,
    }
    if selection.target.locked {
        return Operand::Locked;
    }
    let current = Current::read(doc, selection.target.id);
    Operand::Ready(selection.target.clone(), current)
}

/// What the selected mark's dictionary currently says, in the terms this band
/// can change.
#[derive(Debug, Clone, Copy)]
pub(super) struct Current {
    /// Which of these properties this `/Subtype` can take at all, by the
    /// engine's answer. A property it cannot take has no control, where a value
    /// that is merely `None` still may.
    pub(super) support: MarkupStyleSupport,
    /// `/C` in its own device space.
    pub(super) stroke: Option<Color>,
    /// `/IC` in its own device space, when set.
    pub(super) interior: Option<Color>,
    /// `/BS` `/W`, the border width in points.
    pub(super) width: Option<f64>,
    /// `/CA`, the constant opacity, `0.0`–`1.0`.
    pub(super) alpha: Option<f64>,
    /// `/BS` `/S` and `/D`, as the line-style chooser can show them. Read off
    /// the dictionary: `MarkupSpec` does not carry a dash.
    pub(super) dash: DashReading,
    /// The `/LE` pair the mark draws, for a kind that has one.
    pub(super) endings: Option<(LineEnding, LineEnding)>,
    /// Whether `/LE` is in the dictionary, as opposed to defaulted.
    ///
    /// [`Self::endings`] cannot say: an absent `/LE` and a written
    /// `[/None /None]` both read back as `(None, None)`. It gates the action
    /// that removes the key.
    pub(super) endings_key_present: bool,
}

/// A mark that could not be read: the engine's answer for no subtype, no values
/// and a solid border.
impl Default for Current {
    fn default() -> Self {
        Self {
            support: MarkupStyleSupport::for_subtype(b""),
            stroke: None,
            interior: None,
            width: None,
            alpha: None,
            dash: DashReading::Solid,
            endings: None,
            endings_key_present: false,
        }
    }
}

impl Current {
    /// Read it out of the session, this frame.
    ///
    /// A mark whose geometry the engine cannot model keeps what its dictionary
    /// says for certain — support, opacity, dash and whether `/LE` is there —
    /// and defaults the rest.
    fn read(doc: &OpenDoc, id: ObjId) -> Self {
        let graph = doc.session.graph();
        let Some(Object::Dict(dict)) = doc.session.value(id) else {
            return Self::default();
        };
        let alpha = dict
            .get(b"CA")
            .map(|o| graph.resolve(o))
            .and_then(Object::as_number);
        // The key `set_markup_style` itself decides by, so a control shown here
        // is never a call refused there.
        let subtype = dict
            .get(b"Subtype")
            .map(|o| graph.resolve(o))
            .and_then(Object::as_name)
            .map_or_else(Vec::new, |n| n.as_bytes().to_vec());
        let endings_key_present = dict
            .get(b"LE")
            .map(|o| graph.resolve(o))
            .is_some_and(|o| !matches!(o, Object::Null));
        let current = Self {
            support: MarkupStyleSupport::for_subtype(&subtype),
            alpha,
            dash: linestyle::read(&graph, dict),
            endings_key_present,
            ..Self::default()
        };
        match spec_from_dict(&graph, dict) {
            Ok(spec) => current.with_spec(spec),
            Err(_) => current,
        }
    }

    /// Add the values only the mark's own shape carries: its colours, width and
    /// line endings.
    fn with_spec(mut self, spec: MarkupSpec) -> Self {
        match spec {
            MarkupSpec::Square {
                border,
                interior,
                border_width,
                ..
            }
            | MarkupSpec::Circle {
                border,
                interior,
                border_width,
                ..
            } => {
                self.stroke = border;
                self.interior = interior;
                self.width = Some(border_width);
            }
            MarkupSpec::Polygon {
                border,
                interior,
                width,
                ..
            }
            | MarkupSpec::Cloud {
                border,
                interior,
                width,
                ..
            } => {
                self.stroke = border;
                self.interior = interior;
                self.width = Some(width);
            }
            MarkupSpec::Line {
                color,
                width,
                endings,
                interior,
                ..
            } => {
                self.stroke = Some(color);
                self.interior = interior;
                self.width = Some(width);
                self.endings = Some(endings);
            }
            MarkupSpec::PolyLine {
                color,
                width,
                endings,
                interior,
                ..
            } => {
                self.stroke = Some(color);
                self.interior = interior;
                self.width = Some(width);
                self.endings = Some(endings);
            }
            MarkupSpec::Ink { color, width, .. } => {
                self.stroke = Some(color);
                self.width = Some(width);
            }
            MarkupSpec::TextMarkup { color, .. } => self.stroke = Some(color),
            // `MarkupSpec` is `#[non_exhaustive]`: an unknown kind reads back
            // nothing, as an unreadable one does.
            _ => {}
        }
        self
    }

    /// Whether the Fill swatch draws at all.
    pub(super) const fn offers_fill(self) -> bool {
        self.support.takes_interior
    }

    /// Whether the width field draws.
    pub(super) const fn offers_width(self) -> bool {
        self.support.takes_border && self.width.is_some()
    }

    /// Whether the line-style chooser draws.
    pub(super) const fn offers_dash(self) -> bool {
        self.support.takes_border
    }

    /// Whether the arrowhead chooser draws.
    pub(super) const fn offers_endings(self) -> bool {
        self.support.takes_endings && self.endings.is_some()
    }

    /// Whether the chooser's *Clear the setting* action draws: there is a
    /// chooser to put it in and a `/LE` in the file to take out.
    pub(super) const fn offers_endings_clear(self) -> bool {
        self.offers_endings() && self.endings_key_present
    }
}

/// Which ends of a line carry an arrowhead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ends {
    /// A plain line.
    None,
    /// A head where the drag began.
    Start,
    /// A head where the drag finished — what `canvas::markup` authors.
    End,
    /// A head at each end.
    Both,
}

impl Ends {
    /// In the order the chooser draws them, fewest endings first.
    pub(super) const ALL: &'static [Self] = &[Self::None, Self::Start, Self::End, Self::Both];

    /// Which positions a `/LE` pair occupies, ignoring the shape.
    pub(super) fn of(pair: (LineEnding, LineEnding)) -> Self {
        match (pair.0 != LineEnding::None, pair.1 != LineEnding::None) {
            (false, false) => Self::None,
            (true, false) => Self::Start,
            (false, true) => Self::End,
            (true, true) => Self::Both,
        }
    }

    /// The `/LE` pair for these positions, drawn in `shape`.
    pub(super) fn applied(self, shape: LineEnding) -> (LineEnding, LineEnding) {
        let n = LineEnding::None;
        match self {
            Self::None => (n, n),
            Self::Start => (shape, n),
            Self::End => (n, shape),
            Self::Both => (shape, shape),
        }
    }

    /// What the operator reads.
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::None => r::markup_endings_none(),
            Self::Start => r::markup_endings_start(),
            Self::End => r::markup_endings_end(),
            Self::Both => r::markup_endings_both(),
        }
    }
}

/// The arrowhead shape a `/LE` pair is drawn in, to be carried through a change
/// of position.
///
/// The start's shape if it has one, else the end's; an open arrow, the
/// markup pen's, when the line has neither.
pub(super) fn arrow_shape(pair: (LineEnding, LineEnding)) -> LineEnding {
    [pair.0, pair.1]
        .into_iter()
        .find(|e| *e != LineEnding::None)
        .unwrap_or(LineEnding::OpenArrow)
}
