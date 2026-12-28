//! # `markuppen` — the colour and width the next markup is authored with
//!
//! ## What this closes
//!
//! `RIBBON_IA.md` §5.5 specifies a **Style** group on the Markup tab —
//! *"Colour · Line width · Fill · Opacity"* — and marks it `partial G`,
//! *"colour only"*, describing the **old** shell. This shell had none of it:
//! `MarkupKind::rgb()` returned a hard-coded red, `PEN_WIDTH_PTS` was a
//! hard-coded `2.0`, and the manifest's `colour_swatch` item was declared and
//! never built, so the Style group rendered an empty caption.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/markuppen.md`.

use egui::Color32;
use pdfcer_forms::annot_author::{Color, LineEnding};

use crate::markuppalette as palette;
use pdfcer_gui_prefs::markupkind::{MarkupKind, TextMarkKind};

/// **Which pen** — one variant per default Acrobat keeps a separate key for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenSlot {
    /// Every kind drawn as **linework by a pointer gesture**: rectangle,
    /// ellipse, arrow, polyline, polygon, revision cloud, freehand.
    ///
    /// One slot for seven kinds because Acrobat holds one value across their
    /// seven keys. Called `Shape` rather than `Ink` because [`Pen::ink`] is the
    /// field and `MarkupKind::Ink` is the *freehand* kind — three meanings of
    /// one word, and the enum is where they are told apart.
    Shape,
    /// The highlight band, whether drawn as an area or over found text.
    Highlighter,
    /// `/Underline`.
    Underline,
    /// `/StrikeOut`.
    StrikeOut,
    /// `/Squiggly`.
    ///
    /// Ships at the same red as [`Self::Shape`] and is a separate slot anyway —
    /// see the module header on why two slots that agree today are not one slot.
    Squiggly,
    /// `/Text` — the sticky note.
    Note,
    /// `/FreeText` — the text box.
    ///
    /// Acrobat splits this in two and this shell cannot. `cFreeText` holds a
    /// *border* colour (`#F86464`) and a *text* colour (`#DB3425`), and
    /// `canvas::textannot` authors one `ink` used for both. This slot ships at
    /// Acrobat's **text** colour, because the words are what the operator reads
    /// and a frame is a frame. The divergence is real and is written down here
    /// rather than smoothed over: a pdfcer text box has an Acrobat-red frame
    /// where Acrobat's would be pink.
    TextBox,
    /// `/Stamp` — a framed label.
    Stamp,
    /// `/Caret` — insert and replace text.
    Caret,
}

impl PenSlot {
    /// Every slot, in the order the module header's table lists them.
    pub const ALL: &'static [PenSlot] = &[
        PenSlot::Shape,
        PenSlot::Highlighter,
        PenSlot::Underline,
        PenSlot::StrikeOut,
        PenSlot::Squiggly,
        PenSlot::Note,
        PenSlot::TextBox,
        PenSlot::Stamp,
        PenSlot::Caret,
    ];

    /// **Which pen draws this text-markup kind.** Each of the four takes its
    /// own pen; a text-following highlight shares the area highlight's
    /// swatch, so a highlight is one colour whichever gesture drew it.
    #[must_use]
    pub const fn of_text(kind: TextMarkKind) -> Self {
        match kind {
            TextMarkKind::Highlight => Self::Highlighter,
            TextMarkKind::Underline => Self::Underline,
            TextMarkKind::StrikeOut => Self::StrikeOut,
            TextMarkKind::Squiggly => Self::Squiggly,
        }
    }

    /// **Which pen draws this kind.**
    ///
    #[must_use]
    pub const fn of(kind: MarkupKind) -> Self {
        match kind {
            MarkupKind::Highlight => Self::Highlighter,
            MarkupKind::Rectangle
            | MarkupKind::Ellipse
            | MarkupKind::Arrow
            | MarkupKind::PolyLine
            | MarkupKind::Polygon
            | MarkupKind::Cloud
            | MarkupKind::Ink => Self::Shape,
        }
    }

    /// **Which pen writes this text annotation.**
    ///
    #[must_use]
    pub const fn of_text_annot(kind: crate::wordmarkup::TextAnnotKind) -> Self {
        use crate::wordmarkup::TextAnnotKind as K;
        match kind {
            K::TextBox | K::Callout => Self::TextBox,
            K::Sticky | K::Attachment | K::Sound | K::Screen => Self::Note,
            K::Stamp => Self::Stamp,
            K::Caret => Self::Caret,
        }
    }
}

/// How the Highlight tool's chosen shape reaches the mark it authors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Wash {
    /// Not a highlighter shape: an ordinary markup, or a highlight that
    /// follows the text under the drag.
    #[default]
    Off,
    /// A highlight drawn as the dragged rectangle, never following text.
    Area,
    /// An ellipse, freehand stroke or polygon filled or stroked in the
    /// highlighter's colour and painted Multiply
    /// (`MarkupOptions::highlighter`).
    Shape,
}

/// The stroke width, in PDF points, of a freehand highlighter stroke: a
/// highlighter is a broad nib whatever the shape pen's width.
pub const HIGHLIGHTER_STROKE_PTS: f64 = MAX_WIDTH_PTS;

/// The colour and width the next markup gesture will be authored with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pen {
    /// The comment-linework colour, in the device space it is written in:
    /// `/C` takes grey, RGB or CMYK (ISO 32000-1 §12.5.2, Table 164).
    ///
    /// **DOCUMENT COLOUR.** This is written into the annotation's `/C` and
    /// therefore into the saved file — restyling the application must never
    /// move it, which is the case the theme gate's escape hatch exists for.
    pub ink: Color,
    /// The highlight band's colour, same units and the same warning.
    pub highlighter: Color,
    /// `/Underline`'s colour — [`PenSlot::Underline`]. Same units, same warning.
    pub underline: Color,
    /// `/StrikeOut`'s colour — [`PenSlot::StrikeOut`].
    pub strike_out: Color,
    /// `/Squiggly`'s colour — [`PenSlot::Squiggly`].
    pub squiggly: Color,
    /// The sticky note's colour — [`PenSlot::Note`].
    pub note: Color,
    /// The text box's border **and** painted text — [`PenSlot::TextBox`]. See
    /// that variant on why one value serves two of Acrobat's.
    pub text_box: Color,
    /// The stamp's colour — [`PenSlot::Stamp`].
    pub stamp: Color,
    /// The caret's colour — [`PenSlot::Caret`].
    pub caret: Color,
    /// Border and stroke width, in PDF points.
    ///
    /// Clamped to [`MIN_WIDTH_PTS`]`..=`[`MAX_WIDTH_PTS`] by the control that
    /// sets it — see those constants for why the range is what it is.
    pub width_pts: f64,
    /// **The annotation's constant opacity, `/CA`** — `0.0`–`1.0`, where
    /// `1.0` is fully opaque and is the default.
    ///
    /// # This field is why the mark can be seen THROUGH
    ///
    /// A comment on an engineering drawing sits on top of the thing it is about.
    /// An opaque cloud round a dimension hides the dimension; a 40% one does
    /// not. That is the whole use, and it is the reason the operator's own
    /// argument against a **fill** does not apply here — a translucent outline
    /// obscures nothing.
    ///
    /// # `1.0` writes no key at all, and that is deliberate
    ///
    /// [`Self::opacity_option`] answers `None` at `1.0`. §12.5.2 Table 164 makes
    /// 1.0 the default, so writing it explicitly would add a key that changes
    /// nothing and make a pdfcer-authored opaque annotation textually different
    /// from every other producer's — which is the engine's own reasoning on
    /// `MarkupOptions::opacity`, adopted rather than re-derived.
    ///
    /// ⇒ It also keeps the standing rule for a capability becoming choosable:
    /// **a build which omits nothing must behave as it did before the choice
    /// existed**, byte for byte.
    ///
    /// # Clamped by the control, refused by the engine
    ///
    /// [`MIN_OPACITY`]`..=1.0` at the widget. The engine **refuses** an
    /// out-of-range author-time alpha by name rather than clamping it, because
    /// *"quietly authoring 1.0 would put an opaque annotation on the page while
    /// reporting success"* — so a value that escaped this range would produce a
    /// refusal, not a silent surprise.
    pub opacity: f64,
    /// **The border line style the next mark is drawn in** — `/BS` `/S` and
    /// `/D` (§12.5.4, Table 166).
    ///
    /// # It is a [`crate::linestyle::LineStyle`] and not a `BorderDash`
    ///
    /// Because that type is `Copy` and the engine's is not — see its header,
    /// which carries the whole argument and the reason this struct's `Copy` is
    /// load-bearing. [`Self::dash_option`] is the boundary that builds the
    /// engine's value.
    ///
    /// # Solid ships, and that keeps the standing rule
    ///
    /// [`Self::opacity`]'s doc states the rule this project applies when a
    /// capability becomes choosable: *"a build which omits nothing must behave
    /// as it did before the choice existed, byte for byte."* Unlike the colour
    /// change of 2026-09-06, this one **does** keep it: the default is
    /// [`crate::linestyle::LineStyle::Solid`], `dash_option` answers `None`,
    /// and `MarkupOptions::dash: None` authors *"the solid border pdfcer
    /// authored exclusively before `Pass 258.0`"*. An operator who never opens
    /// the chooser gets the file they got yesterday.
    ///
    /// # ⚠ Ignored by the text-markup family, and that is the format
    ///
    /// A highlight is a colour wash and an underline is its own line; neither
    /// draws a `/BS` border, so `MarkupOptions::dash` is ignored for all four.
    /// The pen carries one value and the highlighter shares it, so the
    /// chooser's tooltip says so — [`crate::text::markup::pen_dash_tooltip`] —
    /// rather than leaving an operator to conclude the setting did not take.
    pub dash: crate::linestyle::LineStyle,
    /// **Draw into the page's own content instead of as a comment.**
    ///
    /// Off by default, so an operator who never touches the switch authors
    /// annotations exactly as before. On, a shape or text markup is committed
    /// through `EditSession::add_markup_as_content`: the same appearance, as
    /// ordinary page objects the object tool moves and deletes. Text boxes,
    /// sticky notes and stamps have no such form and stay comments.
    pub on_page: bool,
    /// **How closely a freehand stroke keeps to the hand's path**, as a
    /// percentage from [`MIN_DETAIL`] (smoothest, fewest segments) to
    /// [`MAX_DETAIL`] (every distinct pointer sample kept).
    ///
    /// [`DEFAULT_DETAIL`] reproduces the quarter-width tolerance freehand
    /// strokes have always been simplified with, so an operator who never
    /// touches the control authors the same bytes. See
    /// [`Self::simplify_tolerance_pts`] for the mapping and its bound.
    pub detail: u8,
    /// **The arrowheads the next freehand stroke or polyline ends in**, as
    /// the `/LE` pair (start, end).
    ///
    /// A freehand stroke with any head is authored as a `/PolyLine` of its
    /// simplified points, because `/Ink` carries no `/LE` (ISO 32000-1
    /// Table 182); with none it stays `/Ink`.
    pub ends: (LineEnding, LineEnding),
    /// Whether the next mark is a highlighter shape; see [`Wash`]. Set only
    /// by the Highlight tool's shape choice, through [`Self::washed`] or
    /// [`Self::area`].
    pub wash: Wash,
}

/// The smoothest freehand stroke offered: tolerance of half the width.
pub const MIN_DETAIL: u8 = 0;

/// Every distinct pointer sample kept: zero tolerance.
pub const MAX_DETAIL: u8 = 100;

/// The quarter-width tolerance, at the middle of the range.
pub const DEFAULT_DETAIL: u8 = 50;

/// The thinnest pen offered.
pub const MIN_WIDTH_PTS: f64 = 0.25;

/// **The most transparent mark offered**, as a fraction.
pub const MIN_OPACITY: f64 = 0.1;

/// The thickest pen offered.
pub const MAX_WIDTH_PTS: f64 = 12.0;

impl Default for Pen {
    /// **The shipped pen: Acrobat's own eight defaults, at 2 pt, opaque.**
    fn default() -> Self {
        Self {
            // DOCUMENT COLOUR: Acrobat's shape-tool red, written into `/C`.
            ink: palette::colour(palette::MARKUP_RED),
            // DOCUMENT COLOUR: Acrobat's highlighter — ORANGE, measured, see
            // `palette`'s header for why that is not the mistake it looks like.
            highlighter: palette::colour(palette::HIGHLIGHTER_ORANGE),
            // DOCUMENT COLOUR: Acrobat's `cUnderline`.
            underline: palette::colour(palette::UNDERLINE_BLUE),
            // DOCUMENT COLOUR: Acrobat's `cStrikeOut`.
            strike_out: palette::colour(palette::STRIKEOUT_PINK),
            // DOCUMENT COLOUR: Acrobat's `cSquiggly` — the same red as the shape
            // pen, under its own key, so it is its own slot.
            squiggly: palette::colour(palette::MARKUP_RED),
            // DOCUMENT COLOUR: Acrobat's `cText` — the sticky note's violet.
            note: palette::colour(palette::NOTE_PURPLE),
            // DOCUMENT COLOUR: Acrobat's `cFreeText` TEXT colour. See
            // `PenSlot::TextBox` on why the text colour and not the border's.
            text_box: palette::colour(palette::MARKUP_RED),
            // DOCUMENT COLOUR: Acrobat's `cStamp`.
            stamp: palette::colour(palette::MARKUP_RED),
            // DOCUMENT COLOUR: Acrobat's `cCaret`.
            caret: palette::colour(palette::CARET_MAGENTA),
            width_pts: 2.0,
            opacity: 1.0,
            // Solid, which writes no dash at all — see the field's own doc
            // comment. Unlike the eight colours above, this default DOES keep
            // the "omits nothing" rule: a build whose operator never opens the
            // chooser authors the same bytes it authored before the chooser
            // existed.
            dash: crate::linestyle::LineStyle::Solid,
            on_page: false,
            detail: DEFAULT_DETAIL,
            ends: (LineEnding::None, LineEnding::None),
            wash: Wash::Off,
        }
    }
}

impl Pen {
    /// Whether either end of the next stroke carries an arrowhead.
    #[must_use]
    pub fn has_arrowheads(self) -> bool {
        self.ends != (LineEnding::None, LineEnding::None)
    }

    /// **The freehand simplification tolerance this pen implies**, in PDF
    /// points: a quarter of the stroke width at [`DEFAULT_DETAIL`], scaling
    /// linearly to zero at [`MAX_DETAIL`] and to half the width at
    /// [`MIN_DETAIL`].
    ///
    /// Half the width is the bound: a simplified centreline within half the
    /// stroke width of every sample still lies inside the line the hand drew,
    /// so the smoothest setting straightens wobble without leaving the stroke.
    #[must_use]
    pub fn simplify_tolerance_pts(self) -> f32 {
        let detail = f32::from(self.detail.min(MAX_DETAIL));
        let quarter = (self.width_pts as f32) / 4.0;
        quarter * (f32::from(MAX_DETAIL) - detail) / f32::from(DEFAULT_DETAIL)
    }

    /// The colour this kind is authored in.
    #[must_use]
    pub fn colour_for(self, kind: MarkupKind) -> Color {
        self.colour_of(PenSlot::of(kind))
    }

    /// The colour this text-markup kind is authored in.
    #[must_use]
    pub fn colour_for_text(self, kind: TextMarkKind) -> Color {
        self.colour_of(PenSlot::of_text(kind))
    }

    /// **The colour in one slot**, in the space it will be written in.
    #[must_use]
    pub fn colour_of(self, slot: PenSlot) -> Color {
        match slot {
            PenSlot::Shape => self.ink,
            PenSlot::Highlighter => self.highlighter,
            PenSlot::Underline => self.underline,
            PenSlot::StrikeOut => self.strike_out,
            PenSlot::Squiggly => self.squiggly,
            PenSlot::Note => self.note,
            PenSlot::TextBox => self.text_box,
            PenSlot::Stamp => self.stamp,
            PenSlot::Caret => self.caret,
        }
    }

    /// **Set one slot's colour** from a screen colour, discarding alpha.
    pub fn set_colour(&mut self, slot: PenSlot, colour: Color32) {
        let (r, g, b) = rgb_of(colour);
        self.set_device_colour(slot, Color::Rgb(r, g, b));
    }

    /// **Set one slot's colour** exactly, in whatever device space it is in.
    pub fn set_device_colour(&mut self, slot: PenSlot, colour: Color) {
        match slot {
            PenSlot::Shape => self.ink = colour,
            PenSlot::Highlighter => self.highlighter = colour,
            PenSlot::Underline => self.underline = colour,
            PenSlot::StrikeOut => self.strike_out = colour,
            PenSlot::Squiggly => self.squiggly = colour,
            PenSlot::Note => self.note = colour,
            PenSlot::TextBox => self.text_box = colour,
            PenSlot::Stamp => self.stamp = colour,
            PenSlot::Caret => self.caret = colour,
        }
    }

    /// One slot's colour as a screen colour, for the swatch that shows it.
    #[must_use]
    pub fn color32_of(self, slot: PenSlot) -> Color32 {
        crate::colourpick::Ink::from(self.colour_of(slot)).screen()
    }

    /// **The colour a sticky note, text box or stamp is authored in.**
    #[must_use]
    pub fn text_annot_colour(self, kind: crate::wordmarkup::TextAnnotKind) -> Color {
        self.colour_of(PenSlot::of_text_annot(kind))
    }

    /// Set the ink colour from a screen colour, discarding alpha.
    pub fn set_ink(&mut self, colour: Color32) {
        self.set_colour(PenSlot::Shape, colour);
    }

    /// **The `/CA` value to author with, or `None` for "write no key".**
    #[must_use]
    pub fn opacity_option(&self) -> Option<f64> {
        (self.opacity < 1.0).then_some(self.opacity)
    }

    /// **The `/BS` dash to author with, or `None` for "write a solid border".**
    #[must_use]
    pub fn dash_option(&self) -> Option<pdfcer_forms::annot_author::BorderDash> {
        self.dash.dash()
    }

    /// This pen drawing a highlighter shape: the shape slot takes the
    /// highlighter's colour, a freehand stroke the broad nib, solid with no
    /// arrowheads.
    #[must_use]
    pub fn washed(self) -> Self {
        Self {
            ink: self.highlighter,
            width_pts: HIGHLIGHTER_STROKE_PTS,
            dash: crate::linestyle::LineStyle::Solid,
            ends: (LineEnding::None, LineEnding::None),
            wash: Wash::Shape,
            ..self
        }
    }

    /// This pen drawing a highlight as the dragged rectangle only.
    #[must_use]
    pub fn area(self) -> Self {
        Self {
            wash: Wash::Area,
            ..self
        }
    }

    /// The ink colour as a screen colour, for the swatch that sets it.
    #[must_use]
    pub fn ink_color32(self) -> Color32 {
        self.color32_of(PenSlot::Shape)
    }
}

/// PDF components from a screen colour.
fn rgb_of(c: Color32) -> (f64, f64, f64) {
    (
        f64::from(c.r()) / 255.0,
        f64::from(c.g()) / 255.0,
        f64::from(c.b()) / 255.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The shipped pen is Acrobat's, slot for slot.**
    #[test]
    fn every_slot_ships_at_the_acrobat_value_it_was_measured_from() {
        let pen = Pen::default();
        let expected = [
            (PenSlot::Shape, palette::MARKUP_RED),
            (PenSlot::Highlighter, palette::HIGHLIGHTER_ORANGE),
            (PenSlot::Underline, palette::UNDERLINE_BLUE),
            (PenSlot::StrikeOut, palette::STRIKEOUT_PINK),
            (PenSlot::Squiggly, palette::MARKUP_RED),
            (PenSlot::Note, palette::NOTE_PURPLE),
            (PenSlot::TextBox, palette::MARKUP_RED),
            (PenSlot::Stamp, palette::MARKUP_RED),
            (PenSlot::Caret, palette::CARET_MAGENTA),
        ];
        assert_eq!(
            expected.len(),
            PenSlot::ALL.len(),
            "a slot was added and this table was not told about it"
        );
        for (slot, bytes) in expected {
            assert_eq!(
                pen.colour_of(slot),
                palette::colour(bytes),
                "{slot:?} does not ship at the Acrobat value it is documented as"
            );
        }
        assert!((pen.width_pts - 2.0).abs() < f64::EPSILON);
    }

    /// **The highlighter is ORANGE, and that is not a typo.**
    #[test]
    fn the_highlighter_is_acrobats_orange_and_not_the_old_yellow() {
        let pen = Pen::default();
        assert_eq!(pen.highlighter, palette::colour([255, 98, 0]));
        assert_ne!(
            pen.highlighter,
            Color::Rgb(1.0, 1.0, 0.0),
            "the highlighter has been put back to this shell's old invented \
             yellow — Acrobat's is #FF6200, measured from cHighlight, and the \
             operator asked for Adobe's value. Yellow is still one click away \
             in the palette as `CLASSIC_YELLOW`."
        );
    }

    /// **Every markup kind reaches a slot, and the geometric family shares
    /// one.**
    #[test]
    fn every_kind_takes_the_slot_it_is_documented_to_take() {
        let pen = planted();
        for kind in MarkupKind::ALL {
            let slot = PenSlot::of(*kind);
            let expected = if matches!(kind, MarkupKind::Highlight) {
                PenSlot::Highlighter
            } else {
                PenSlot::Shape
            };
            assert_eq!(slot, expected, "{kind:?} took the wrong pen");
            assert_eq!(
                pen.colour_for(*kind),
                pen.colour_of(slot),
                "{kind:?}'s colour did not come from its own slot"
            );
        }
    }

    /// **Every slot is separately settable, and setting one moves nothing
    /// else.**
    #[test]
    fn setting_one_slot_leaves_the_other_seven_alone() {
        for target in PenSlot::ALL {
            let mut pen = planted();
            let before = pen_slots(&pen);
            // NOT A THEME COLOUR: an arbitrary value distinct from every
            // planted one, so "did this slot move" is unambiguous.
            pen.set_colour(*target, Color32::from_rgb(1, 2, 3));
            assert_eq!(
                pen.colour_of(*target),
                Color::Rgb(1.0 / 255.0, 2.0 / 255.0, 3.0 / 255.0),
                "{target:?} did not take the colour it was given"
            );
            for (i, other) in PenSlot::ALL.iter().enumerate() {
                if other == target {
                    continue;
                }
                assert_eq!(
                    pen.colour_of(*other),
                    before[i],
                    "setting {target:?} also moved {other:?}"
                );
            }
        }
    }

    /// The three text-annotation kinds land on three different slots.
    #[test]
    fn the_three_text_annotation_kinds_do_not_share_a_pen() {
        use crate::wordmarkup::TextAnnotKind;
        // The attachment and sound markers and the media frame are drawn by
        // pdfcer like a note's icon, and take the note's colour by design; they
        // are pinned to it below. A callout is a text box with a leader, and
        // takes the text box's pen by design.
        let kinds: Vec<TextAnnotKind> = TextAnnotKind::ALL
            .iter()
            .copied()
            .filter(|k| {
                !matches!(
                    k,
                    TextAnnotKind::Attachment
                        | TextAnnotKind::Sound
                        | TextAnnotKind::Screen
                        | TextAnnotKind::Callout
                )
            })
            .collect();
        let slots: Vec<PenSlot> = kinds.iter().map(|k| PenSlot::of_text_annot(*k)).collect();
        for i in 0..slots.len() {
            for j in (i + 1)..slots.len() {
                assert_ne!(
                    slots[i], slots[j],
                    "{:?} and {:?} share a pen slot",
                    kinds[i], kinds[j]
                );
            }
        }
        // …and the sticky note is on the note slot specifically, which is the
        // one whose Acrobat value differs from the shape pen's.
        assert_eq!(PenSlot::of_text_annot(TextAnnotKind::Sticky), PenSlot::Note);
        assert_eq!(
            PenSlot::of_text_annot(TextAnnotKind::Attachment),
            PenSlot::Note
        );
        assert_eq!(PenSlot::of_text_annot(TextAnnotKind::Sound), PenSlot::Note);
        assert_eq!(PenSlot::of_text_annot(TextAnnotKind::Screen), PenSlot::Note);
        assert_eq!(
            Pen::default().text_annot_colour(TextAnnotKind::Sticky),
            palette::colour(palette::NOTE_PURPLE)
        );
    }

    /// **THE TOLERANCE FOLLOWS THE WIDTH.**
    #[test]
    fn the_tolerance_follows_the_width() {
        for width in [MIN_WIDTH_PTS, 0.5, 2.0, 7.5, MAX_WIDTH_PTS] {
            let pen = Pen {
                width_pts: width,
                ..Pen::default()
            };
            let expected = (width as f32) / 4.0;
            assert!(
                (pen.simplify_tolerance_pts() - expected).abs() < 1e-6,
                "at {width} pt the tolerance is {} and must be {expected} — a \
                 quarter of the width, so the simplified centreline stays \
                 inside the stroke",
                pen.simplify_tolerance_pts()
            );
        }
    }

    /// **DETAIL SPANS ZERO TO HALF THE WIDTH**, and the default is unchanged.
    #[test]
    fn detail_spans_every_sample_to_half_the_width() {
        let at = |detail| {
            Pen {
                width_pts: 2.0,
                detail,
                ..Pen::default()
            }
            .simplify_tolerance_pts()
        };
        assert!(
            at(MAX_DETAIL).abs() < 1e-6,
            "full detail keeps every sample"
        );
        assert!(
            (at(DEFAULT_DETAIL) - 0.5).abs() < 1e-6,
            "default is a quarter width"
        );
        assert!(
            (at(MIN_DETAIL) - 1.0).abs() < 1e-6,
            "smoothest is half the width"
        );
        assert!(at(25) > at(75), "less detail means a looser tolerance");
        assert_eq!(Pen::default().detail, DEFAULT_DETAIL);
    }

    /// A pen with eight distinguishable colours, one per slot.
    fn planted() -> Pen {
        let mut pen = Pen::default();
        for (i, slot) in PenSlot::ALL.iter().enumerate() {
            #[allow(clippy::cast_possible_truncation)]
            let step = (i as u8) * 16 + 8;
            // NOT A THEME COLOUR: eight distinguishable test values, so an
            // assertion says which slot was taken rather than which default
            // happened to match.
            pen.set_colour(*slot, Color32::from_rgb(step, step, step));
        }
        pen
    }

    /// Every slot's colour, in [`PenSlot::ALL`] order.
    fn pen_slots(pen: &Pen) -> Vec<Color> {
        PenSlot::ALL.iter().map(|s| pen.colour_of(*s)).collect()
    }

    /// A colour survives the round trip through the picker unchanged.
    #[test]
    fn a_colour_round_trips_through_the_swatch() {
        // DOCUMENT COLOUR: four `/DeviceRGB` values round-tripping through the
        // picker. Nothing here is chrome and no theme is involved; the endpoints
        // are chosen to catch an off-by-one scale factor.
        for original in [
            Color32::from_rgb(0, 0, 0),
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(217, 41, 41),
            Color32::from_rgb(1, 128, 254),
        ] {
            let mut pen = Pen::default();
            pen.set_ink(original);
            assert_eq!(
                pen.ink_color32(),
                original,
                "a colour changed on its way to the document and back"
            );
        }
    }

    /// An out-of-range component clamps rather than wrapping to a nonsense
    /// colour.
    #[test]
    fn an_impossible_component_clamps_instead_of_wrapping() {
        // DOCUMENT COLOUR: expected `/DeviceRGB` results, not palette entries.
        let swatch = |colour| {
            let mut pen = Pen::default();
            pen.set_device_colour(PenSlot::Shape, colour);
            pen.ink_color32()
        };
        assert_eq!(
            swatch(Color::Rgb(2.0, -1.0, 0.5)),
            Color32::from_rgb(255, 0, 128)
        );
        // DOCUMENT COLOUR: an expected `/DeviceRGB` result.
        assert_eq!(
            swatch(Color::Rgb(f64::NAN, 1.0, 0.0)),
            Color32::from_rgb(0, 255, 0)
        );
    }

    /// The shipped width is reachable on the control that sets it.
    #[test]
    fn the_shipped_width_is_reachable_on_its_own_control() {
        const {
            assert!(MIN_WIDTH_PTS > 0.0, "a zero width is device-dependent");
            assert!(MAX_WIDTH_PTS > MIN_WIDTH_PTS);
        }
        assert!(
            (MIN_WIDTH_PTS..=MAX_WIDTH_PTS).contains(&Pen::default().width_pts),
            "the shipped width is not reachable on its own control"
        );
    }
}
