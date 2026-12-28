//! # `panels::properties::markup` — restyling a markup that is already on the
//! page
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/markup.md`.

use egui::Ui;
use pdfcer_annot::markup_note::MarkupStyleSupport;
use pdfcer_forms::annot_author::{Color, LineEnding, MarkupSpec};

use crate::text::panels::properties as t;
use pdfcer_gui_base::annotkind::AnnotKind;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;

// `Reach` lives in the SUBMODULE and is used here. See its own doc for why:
// it is the seam between two verbs rather than a property of either, and R2
// gave it the file with the room. The parent still owns the routing `match`.
use textannot::Reach;

use rows::{cloud_row, colour_row, dash_row, endings_row, fill_row, opacity_row, width_row};

/// The region this section publishes.
pub const REGION: &str = "properties.markup"; // ui-text-exempt: trace region name, never displayed

/// The narrowest border this shell offers.
const MIN_WIDTH_PT: f64 = 0.25;

/// The widest.
const MAX_WIDTH_PT: f64 = 12.0;

/// The width of the Line style chooser, in points.
const DASH_WIDTH: f32 = 180.0;

/// **Draw the selected markup's style controls, or nothing.**
pub fn section(ui: &mut Ui, doc: &OpenDoc, actions: &mut Vec<Action>) -> bool {
    let Some(selection) = doc.selection.annot() else {
        return false;
    };
    // Markup only. A ce dimension is `super::dimension`'s, and the
    // distinction is in the type rather than in a string comparison so that
    // routing one to the wrong verb is a compile error. Restyling a ce
    // dimension through `set_markup_style` regenerates it as a bare line with
    // its label and witness lines gone.
    // A link is `Markup` by kind and has no markup style; its section is
    // `super::link`.
    if selection.target.kind != AnnotKind::Markup || selection.target.subtype == "Link" {
        return false;
    }
    // Cloned rather than borrowed: `AnnotTarget` carries the `/Subtype` as an
    // owned `String`, so it is not `Copy`, and the three rows below each need
    // the page and the id. One clone per frame of one small record is cheaper
    // than threading a borrow through a section that also reads the session.
    let target = selection.target.clone();

    crate::diag::ui_rect(REGION, ui.max_rect());
    // No `.strong()` — R84 / DEFECTS.md D11: no theme this project ships
    // renders it legibly on a panel.
    ui.label(t::markup_heading());
    ui.label(
        egui::RichText::new(t::markup_subtype(&target.subtype))
            .small()
            .weak(),
    );

    // **Locked is R9's "temporarily unavailable", so it GREYS with a reason
    // rather than vanishing.**
    //
    // §12.5.3 Table 165 bit 8 says a locked annotation's properties "shall not
    // be changed by the user interface", and the engine refuses
    // `set_markup_style` for one by name. That is a property of *this*
    // annotation rather than of this build — click a different mark and the
    // controls work — which is exactly the case R9 reserves greying for, and
    // exactly the case where making the controls absent would read as pdfcer
    // being unable to restyle anything.
    if target.locked {
        ui.label(egui::RichText::new(t::markup_locked()).small().weak());
        ui.separator();
        return true;
    }

    // Read from the SESSION every frame, never from a cache, and read
    // through the SAME function the selection was made with.
    //
    // The verb this section raises rewrites the very values it displays, and an
    // action is applied *after* the frame that raised it — so a cached copy
    // would be stale for exactly the frame the operator is looking at, which is
    // the frame they judge the result on.
    //
    // `page_annotations` is `canvas::selection::annot::selectable_on`'s own
    // source, so a mark this section can restyle is by construction a mark the
    // canvas could select. A second reader — a `/Annots` walk of this module's
    // own — would eventually disagree about which annotations exist, and the
    // symptom would be controls drawn for a selection that no verb could name.
    let current = Current::read(doc, target.id);

    // **WHICH VERB REACHES THIS MARK — one `match`, and the compiler checks
    // it.**
    //
    // Two verbs over two spec families, and the arms below are the whole
    // routing decision:
    //
    // | arm | verb | reader |
    // |---|---|---|
    // | `Markup` | `set_markup_style` | `annot_author::spec_from_dict` |
    // | `TextAnnot` | `set_text_annot_style` | `annot_author::text_spec_from_dict` |
    // | `Neither` | — | both readers refused |
    //
    // A `match` rather than two `if`s, and that is a correctness requirement
    // rather than a style preference: a third verb, or a fourth face, arrives
    // here as a non-exhaustive-match error instead of as a mark that quietly
    // falls through to the refusal sentence. **A routing decision that can be
    // got wrong silently produces live controls whose every press is refused.**
    //
    // Both predicates are the engine's own readers succeeding — the SAME
    // calls the two verbs make — rather than subtype lists written here. A list
    // is correct today and wrong on the day the engine adds a subtype, and
    // wrong in the silent direction: withholding a control that had started
    // working.
    match &current.reach {
        Reach::Markup => markup_rows(ui, &current, &target, actions),
        Reach::TextAnnot(reading) => textannot::rows(ui, reading, &target, actions),
        Reach::Neither => {
            ui.label(
                egui::RichText::new(t::markup_not_restylable())
                    .small()
                    .weak(),
            );
        }
    }
    // What every annotation outside `set_markup_style`'s family takes: its
    // opacity, a marker's icon colour, and the redraw a refusal left behind.
    if !matches!(current.reach, Reach::Markup) {
        if let Some(marker) = current.marker {
            anyannot::marker_row(ui, marker, &target, actions);
        } else if matches!(current.reach, Reach::Neither) {
            anyannot::facts_row(ui, doc, &target);
        }
        anyannot::opacity_row(ui, current.alpha, &target, actions);
    }
    anyannot::offer_row(ui, doc.redraw_offer.as_ref(), &target, actions);
    ui.separator();
    true
}

/// **The rows `set_markup_style` can commit**, behind one arm of [`section`]'s
/// `match`.
fn markup_rows(
    ui: &mut Ui,
    current: &Current,
    target: &pdfcer_gui_base::annotselection::AnnotTarget,
    actions: &mut Vec<Action>,
) {
    colour_row(ui, current, target, actions);
    fill_row(ui, current, target, actions);
    width_row(ui, current, target, actions);
    // Directly under the width, because the two are one subject — *what the
    // line looks like* — and the Format tab's band puts them adjacent for the
    // same reason. A panel is read top to bottom, and an operator setting a
    // mark's linework should not have to read past the arrowheads to finish.
    dash_row(ui, current, target, actions);
    cloud_row(ui, current, target, actions);
    endings_row(ui, current, target, actions);
    opacity_row(ui, current, target, actions);

    ui.label(egui::RichText::new(t::markup_note()).small().weak());
}

/// What the selected mark's dictionary currently says, in the terms this
/// section can change — **and whether it can change any of them at all**.
#[derive(Debug, Clone)]
struct Current {
    /// **Which style verb reaches this mark, if either does.**
    ///
    /// ⚠ **Not a `bool`, and the reason is the whole of this field.** A `bool`
    /// can only answer *"is it the verb I know about?"*, and a `false` there
    /// means both *"nothing is possible"* and *"nothing THIS verb can do" —
    /// with nothing in the type to say which. For a sticky note the second is
    /// true and the first is false, so a `bool` would produce the refusal
    /// sentence over a mark whose icon and colour are changeable.
    ///
    /// [`Reach`] says which, in a type whose arms the compiler makes
    /// exhaustive.
    ///
    /// It is a field rather than a recomputation because the answer is already
    /// in hand — the read below has to call the engine's readers regardless —
    /// and two calls to one function is how the panel and the verb come to
    /// disagree about the same annotation.
    reach: Reach,
    /// **Which of these properties this `/Subtype` can take at all — the
    /// ENGINE's answer, not this module's.**
    ///
    /// `pdfcer-core`'s `MarkupStyleSupport::for_subtype` is asked once, off the
    /// annotation's own `/Subtype`, and [`fill_row`], [`width_row`] and
    /// [`endings_row`] consult it before drawing anything.
    ///
    /// ⚠ **This shell keeps no subtype list of its own.** Which shapes carry
    /// an `/IC`, which have a border to widen and which have `/LE` is four
    /// subtypes' worth of the engine's knowledge, and a copy of it here is
    /// correct until the first subtype gains or loses one. The row is
    /// **absent** when the answer is `false`, for the R9 reason, and a cloud is
    /// handled correctly because `for_subtype(b"Polygon")` says so rather than
    /// because this module
    /// remembered that a revision cloud is a `/Polygon` in the file.
    ///
    /// It is not the same question as [`Self::reach`] and neither
    /// subsumes the other: `reach` asks *which verb can read this mark at all*,
    /// this asks *which of that verb's properties mean anything*. A `/Highlight` answers **yes** to the first
    /// and **no** to `takes_border` — which is exactly the mark the engine now
    /// refuses a width for.
    support: MarkupStyleSupport,
    /// `/C`, as a swatch can show it, and whether showing it cost a conversion.
    colour: Swatch,
    /// `/IC`, when [`Self::support`] says the shape has one. `None` inside means
    /// *no fill*, which is the state this shell authors and the state Acrobat
    /// defaults to.
    interior: Swatch,
    /// `/BS` `/W`, the border width in points.
    ///
    /// A **value**, from the `MarkupSpec` arm that has one. Whether the row is
    /// offered is `support.takes_border`; see the module header's distinction
    /// between a value read and a capability question.
    width: Option<f64>,
    /// `/CA`, the constant opacity.
    alpha: Option<f64>,
    /// **`/BS` `/S` and `/D` — the border's line style**, as the chooser shows
    /// it.
    ///
    /// Read off the **dictionary**, not off the spec, and that is the same
    /// exception `/CA` is rather than a departure from this struct's rule. A
    /// dash cuts across `MarkupSpec`'s variants rather than belonging to any
    /// one of them, so `pdfcer-core` carries it in `AppearanceOptions` beside
    /// the spec instead of inside it and `spec_from_dict` returns none. The
    /// engine's own reader is `pub(crate)`, so
    /// [`pdfcer_gui_base::linestyle::read`] is this shell's copy of it —
    /// declared as a copy in that function's header, with the bound on what a
    /// divergence can cost written down beside it.
    ///
    /// It therefore travels **through** `from_spec` rather than being derived
    /// in it, exactly as `alpha` and `endings_key_present` do, and for the same
    /// reason: it is a fact about the dictionary that the spec reader does not
    /// carry.
    dash: pdfcer_gui_base::linestyle::DashReading,
    /// `/LE`, the pair of line endings the mark currently draws.
    ///
    /// Also a value, carried by the `Line` and `PolyLine` arms — a fact the
    /// compiler checks. `support.takes_endings` is what decides
    /// whether the choosers appear.
    endings: Option<(LineEnding, LineEnding)>,
    /// **Whether `/LE` is actually IN the dictionary**, as distinct from
    /// being supplied by Table 176's default on the way through
    /// `spec_from_dict`.
    ///
    /// The one thing [`Self::endings`] cannot tell anybody: the spec reader
    /// hands back `(None, None)` both for a `/Line` with no `/LE` and for one
    /// carrying `/LE [/None /None]`, because those two draw the same picture.
    /// Correct for a reader whose job is the picture; useless to the *Clear the
    /// setting* control, whose whole subject is the difference. So the key is
    /// looked for on the dictionary itself.
    endings_key_present: bool,
    /// `/BE` intensity, `0..=2`, when the border is cloudy; `None` when straight.
    cloud: Option<f64>,
    /// `/C` of a mark `set_marker_style` takes (`MARKER_SUBTYPES`); `None`
    /// for every other subtype.
    marker: Option<Swatch>,
}

/// An annotation colour as the file stores it, in its own device space.
#[derive(Debug, Clone, Copy, Default)]
struct Swatch {
    /// `None` when there is no such key or it names no device space §8.6.3
    /// defines.
    color: Option<Color>,
}

impl Swatch {
    /// The colour as the screen draws it, for a test.
    #[cfg(test)]
    fn rgb(self) -> Option<[u8; 3]> {
        self.color.map(|c| {
            let [r, g, b, _] = pdfcer_gui_base::colourpick::Ink::from(c)
                .screen()
                .to_array();
            [r, g, b]
        })
    }
}

/// One swatch over `shown` in its own space, opening on `absent` when there is
/// none; `Some` once, on the frame its picker closed changed, so a drag across
/// the picker is one edit.
fn pick(ui: &mut Ui, salt: &str, shown: Swatch, absent: Color, region: &str) -> Option<Color> {
    use pdfcer_gui_base::colourpick::{Ink, Pick, Shown, Spaces, show};
    let ink = Ink::from(shown.color.unwrap_or(absent));
    // The hint is shown for a mixed value only, which one mark never has.
    show(
        ui,
        salt,
        Shown::Agreed(Pick { ink, opacity: None }),
        Spaces::ALL,
        region,
        "",
    )
    .map(|p| p.ink.into())
}

/// Even "nothing to show" asks the engine what the properties are.
impl Default for Current {
    fn default() -> Self {
        Self {
            reach: Reach::Neither,
            support: MarkupStyleSupport::for_subtype(b""),
            colour: Swatch::default(),
            interior: Swatch::default(),
            width: None,
            alpha: None,
            // Solid, which is what `linestyle::read` answers for an annotation
            // with no `/BS` at all — so an unreadable dictionary and a plainly
            // solid one show the same chooser, and neither invents a dash.
            dash: pdfcer_gui_base::linestyle::DashReading::Solid,
            endings: None,
            endings_key_present: false,
            cloud: None,
            marker: None,
        }
    }
}

impl Current {
    /// Read it out of the session, this frame.
    fn read(doc: &OpenDoc, id: pdfcer_model::object::ObjId) -> Self {
        use pdfcer_model::object::Object;

        let graph = doc.session.graph();
        let Some(Object::Dict(dict)) = doc.session.value(id) else {
            return Self::default();
        };
        // `/CA` straight off the dictionary rather than through the spec: it is
        // not part of `MarkupSpec` at all — the engine's own note says it
        // composites the annotation onto the page rather than affecting what
        // the appearance draws, which is why `set_markup_style` applies it to
        // the dictionary directly.
        // `ObjectGraph::resolve` comes from the TRAIT, so it has to be in
        // scope. Reaching for the inherent method — there is none — is the
        // error a reader will hit first, and importing the trait beside the use
        // is what makes the call read as what it is: an indirect reference
        // followed through the session's overlay rather than through the base
        // file, so an unsaved edit is visible.
        use pdfcer_model::graph::ObjectGraph;
        let alpha = dict
            .get(b"CA")
            .map(|o| graph.resolve(o))
            .and_then(Object::as_number);

        let support = subtype_support(&graph, dict);

        // Presence, not value — see `Self::endings_key_present`. This is
        // the one fact `spec_from_dict` erases, and the *Clear the setting*
        // button exists to act on it.
        let endings_key_present = dict
            .get(b"LE")
            .map(|o| graph.resolve(o))
            .is_some_and(|o| !matches!(o, Object::Null));

        // Read BEFORE `spec_from_dict` and carried across its refusal is not
        // needed here — a mark the spec reader refuses gets no rows at all
        // (`Self::reach`) — but it is read off the dictionary for the same
        // reason `/CA` is: the spec has no dash in it to read.
        let dash = pdfcer_gui_base::linestyle::read(&graph, dict);

        let (markup, text) = readers(&graph, dict);
        let stamp_label = stamp_label(doc, id);

        let mut current = Self::from_spec(
            markup.as_ref(),
            text.as_ref()
                .and_then(textannot::Reading::of)
                .map(|r| r.with_stamp_label(stamp_label)),
            support,
            alpha,
            dash,
            endings_key_present,
        );
        // The swatch shows the colour as written: an absent, empty or
        // malformed `/C` is no colour, not the subtype's default.
        if let Ok(marker) = doc.session.annotations().marker_color(id) {
            current.marker = Some(swatch_of(marker.entry.color().as_ref()));
        }
        current
    }

    /// The pure half: everything this section shows, derived from the spec the
    /// engine read (or from its absence).
    fn from_spec(
        spec: Option<&MarkupSpec>,
        text: Option<textannot::Reading>,
        support: MarkupStyleSupport,
        alpha: Option<f64>,
        dash: pdfcer_gui_base::linestyle::DashReading,
        endings_key_present: bool,
    ) -> Self {
        let Some(spec) = spec else {
            // `alpha` is carried: `set_annot_opacity` writes `/CA` on any
            // annotation, so the opacity row is offered for these too.
            return Self {
                reach: text.map_or(Reach::Neither, |r| Reach::TextAnnot(Box::new(r))),
                alpha,
                ..Self::default()
            };
        };
        let (colour, width) = stroke_of(spec);
        let interior = interior_of(spec);
        Self {
            reach: Reach::Markup,
            support,
            colour,
            interior,
            width,
            alpha,
            // Carried through untouched, like `alpha`. There is no arm to
            // derive it from — a dash is not in `MarkupSpec` at all — and no
            // decision to take about it here: the chooser's absence for a
            // borderless subtype is `support.takes_border`'s answer, and the
            // reading itself is the dictionary's.
            dash,
            // The pair a `/Line` or `/PolyLine` draws, from the arms that
            // carry one. Whether the control is offered is
            // `support.takes_endings`' answer.
            endings: match spec {
                MarkupSpec::Line { endings, .. } | MarkupSpec::PolyLine { endings, .. } => {
                    Some(*endings)
                }
                _ => None,
            },
            endings_key_present,
            cloud: match spec {
                MarkupSpec::Square { border_effect, .. } => *border_effect,
                MarkupSpec::Cloud { intensity, .. } => Some(*intensity),
                _ => None,
            },
            // A markup subtype is never a marker; `read` fills this for one.
            marker: None,
        }
    }

    // -----------------------------------------------------------------------
    // WHETHER a row is drawn — one question, one place, testable
    //
    // The three rows take a `Ui` and can only be exercised by driving the
    // binary; these take nothing and are reachable from a unit test, which is
    // what lets `the_engines_answer_is_what_hides_a_row_not_the_spec_arm`
    // falsify the claim in both directions. Two call sites spelling
    // `takes_border && width.is_some()` slightly differently is the same drift
    // the whole request was about, one level down.
    // -----------------------------------------------------------------------

    /// Whether the Fill row draws.
    const fn offers_fill(&self) -> bool {
        self.support.takes_interior
    }

    /// Whether the width row draws.
    const fn offers_width(&self) -> bool {
        self.support.takes_border && self.width.is_some()
    }

    /// Whether the Line style row draws.
    const fn offers_dash(&self) -> bool {
        self.support.takes_border
    }

    /// Whether the Cloudy border row draws.
    const fn offers_cloud(&self) -> bool {
        self.support.takes_border_effect
    }

    /// Whether the two ending choosers draw.
    const fn offers_endings(&self) -> bool {
        self.support.takes_endings && self.endings.is_some()
    }

    /// Whether the *Clear the setting* button draws under them.
    ///
    /// Strictly narrower than [`Self::offers_endings`]: there has to be a
    /// chooser to sit under **and** a `/LE` in the file to take out.
    const fn offers_endings_clear(&self) -> bool {
        self.offers_endings() && self.endings_key_present
    }
}

/// The engine's capability answer for the annotation's `/Subtype`.
fn subtype_support<G: pdfcer_model::graph::ObjectGraph + ?Sized>(
    graph: &G,
    dict: &pdfcer_model::object::Dict,
) -> MarkupStyleSupport {
    use pdfcer_model::object::Object;
    // **The capability question, asked of the engine, off the same key
    // the engine itself reads.** `set_markup_style` derives its
    // `MarkupStyleSupport` from `/Subtype` on the annotation dictionary
    // and refuses a property the answer excludes before anything is
    // regenerated. Reading the same key through the same
    // function is what makes a row drawn here and a call refused there
    // impossible to disagree.
    let subtype = dict
        .get(b"Subtype")
        .map(|o| graph.resolve(o))
        .and_then(Object::as_name)
        .map_or_else(Vec::new, |n| n.as_bytes().to_vec());
    MarkupStyleSupport::for_subtype(&subtype)
}

/// The markup spec, or failing that the text-annotation spec, the engine reads off `dict`.
fn readers<G: pdfcer_model::graph::ObjectGraph + ?Sized>(
    graph: &G,
    dict: &pdfcer_model::object::Dict,
) -> (
    Option<MarkupSpec>,
    Option<pdfcer_forms::annot_author::TextAnnotSpec>,
) {
    use pdfcer_forms::annot_author::{spec_from_dict, text_spec_from_dict};
    // **The one call**, and its verdict is carried rather than
    // recomputed. `.ok().as_ref()` turns the refusal into the `None` that
    // [`Self::from_spec`] reads as *"the style verb does not reach this
    // mark"* — which is precisely what a `SpecReadError` means to
    // `set_markup_style`, since that verb's next line after this same call
    // is `?`.
    // **Both readers, in order, and the second only when the first
    // refuses.** `spec_from_dict`'s arms and `text_spec_from_dict`'s are
    // disjoint — no `/Subtype` is read by both — so the order is a saving
    // rather than a precedence rule, and the `?`-shaped fallback below
    // reads as one because of it.
    //
    // The second call is what makes [`Reach::TextAnnot`] reachable, and it
    // is the same call `set_text_annot_style` opens with. The panel and the
    // verb ask the same function about the same dictionary, which is what
    // makes a row drawn here and a call refused there impossible to
    // disagree.
    let markup = spec_from_dict(graph, dict).ok();
    let text = markup
        .is_none()
        .then(|| text_spec_from_dict(graph, dict).ok())
        .flatten();
    (markup, text)
}

/// The stamp's label parameters, read through the session.
fn stamp_label(
    doc: &OpenDoc,
    id: pdfcer_model::object::ObjId,
) -> Option<pdfcer_annot::annot::StampLabelParameters> {
    // **The stamp's label parameters, and the ONE call that needs the
    // session rather than the spec.**
    //
    // A stamp's label size is not in `TextAnnotSpec` and cannot be — it is
    // recovered by parsing the annotation's `/AP` `/N` content stream for
    // its `Tf`, or by reading `/DA` when one is present. So it needs the
    // object graph *and* the R45 staging buffer behind it, which is why
    // this is the session method and not `annot::stamp_label_parameters_in`
    // with a `StreamSource::Contiguous(doc.bytes())`: a stamp authored this
    // session has its appearance staged, not on disk, and the contiguous
    // form would answer `None` for exactly the stamp the operator just
    // placed and is now looking at.
    //
    // `.ok().flatten()` collapses two different `None`s that mean the
    // same thing HERE and nothing else: `Err(AnnotationNotFound)` — the id
    // is not an annotation on any page of this session — and `Ok(None)`,
    // which is the engine's honest answer for a stamp whose appearance
    // shows no text (Acrobat's custom stamps are artwork). Both produce an
    // absent size row, which is the correct outcome for both, and the panel
    // has nothing different to say about them.
    doc.session
        .annotations()
        .stamp_label_parameters(id)
        .ok()
        .flatten()
}

/// The stroke colour and width a markup spec carries.
fn stroke_of(spec: &MarkupSpec) -> (Swatch, Option<f64>) {
    match spec {
        MarkupSpec::Square {
            border,
            border_width,
            ..
        }
        | MarkupSpec::Circle {
            border,
            border_width,
            ..
        } => (swatch_of(border.as_ref()), Some(*border_width)),
        MarkupSpec::Polygon { border, width, .. } | MarkupSpec::Cloud { border, width, .. } => {
            (swatch_of(border.as_ref()), Some(*width))
        }
        MarkupSpec::Line { color, width, .. }
        | MarkupSpec::PolyLine { color, width, .. }
        | MarkupSpec::Ink { color, width, .. } => (swatch_of(Some(color)), Some(*width)),
        // A text markup has a colour and no border at all — its shape is
        // `/QuadPoints` and there is nothing to stroke, so the arm has no
        // width to hand over.
        //
        // ⚠ **The `None` here is not what withholds the width row.**
        // `support.takes_border` decides that, and it is the engine's to
        // say. `set_markup_style` answers
        // `EditError::StylePropertyNotApplicable` for a width on a text
        // markup before touching the file, so a row drawn from this arm
        // could not commit anyway.
        MarkupSpec::TextMarkup { color, .. } => (swatch_of(Some(color)), None),
        // `MarkupSpec` is `#[non_exhaustive]`. A kind this build does
        // not know the shape of gets no readback and no Clear, which is
        // the same answer a refused parse gets and for the same reason.
        _ => (Swatch::default(), None),
    }
}

/// The interior colour a markup spec carries, if its arm has one.
fn interior_of(spec: &MarkupSpec) -> Swatch {
    // The interior VALUE, read off the spec arm because that is where a
    // value lives — only these arms have an `interior` field and the
    // compiler checks which.
    //
    // ⚠ **This `match` is not the capability answer.** Whether a subtype
    // has an `/IC` at all is `support.takes_interior`, and [`fill_row`] is
    // what asks it; this arm list supplies the colour and stops there. A
    // comment recording that a list was checked against the engine source
    // is a comment that goes stale the first time the engine changes and
    // nothing says so — which includes the cloud: `for_subtype(b"Polygon")`
    // is what says a revision cloud has an `/IC`, rather than this module
    // remembering that a cloud is a `/Polygon` in the file.
    match spec {
        MarkupSpec::Square { interior, .. }
        | MarkupSpec::Circle { interior, .. }
        | MarkupSpec::Polygon { interior, .. }
        | MarkupSpec::Cloud { interior, .. }
        | MarkupSpec::Line { interior, .. } => swatch_of(interior.as_ref()),
        _ => Swatch::default(),
    }
}

/// An annotation's `/C` or `/IC` as a swatch shows it.
fn swatch_of(color: Option<&Color>) -> Swatch {
    Swatch {
        color: color.copied(),
    }
}

// The seven per-property rows. `rows.rs`'s header carries the seam and the
// contract; the short version is that a row knows its own control and nothing
// else, and everything that decides WHICH rows exist lives here.
/// The `/BE /I` intensity every revision cloud this shell authors carries.
///
/// It is the whole of a cloud's difference from a polygon. Table 167's
/// `I` row is typed `number` and constrained *"in the range 0 to 2"* —
/// a CONTINUOUS range, not the enumeration `{0, 1, 2}` it is routinely
/// mis-read as; `pdfcer-core`'s `MarkupSpec::Cloud` carries the evidence
/// (the sibling `S` row in the same four-line table uses the standard's
/// enumeration idiom, and `I` does not). So a shell may pick any value
/// in the range and 1.0 is a choice rather than the only legal one.
///
/// **1.0 is Acrobat's own default cloud**, which is the whole argument.
/// The standing tie-breaker for anything an operator will compare
/// against the program they are replacing is *make it work the way the
/// other program does*, and a reviewer who draws a cloud in pdfcer and a
/// cloud in Acrobat over the same drawing must not be able to tell which
/// is which by the size of the scallop.
///
/// It is deliberately **not** exposed as a control. `markup.line_width`,
/// `markup.fill` and `markup.opacity` are all in
/// `pdfcer_gui::shell::manifest::PLANNED` for the same reason — Style sets the
/// NEXT markup's properties and only colour has a control today — and a
/// cloud-intensity slider arriving before a line-width one would be this
/// shell offering the ninth-most-wanted property first.
pub const CLOUD_INTENSITY: f64 = 1.0;

mod rows;

mod anyannot;
mod textannot;
mod textbox;

#[cfg(test)]
mod tests;
