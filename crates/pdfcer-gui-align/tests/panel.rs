//! Drives the panel and handles headlessly with simulated clicks.

use std::collections::BTreeMap;

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Response, Ui, Vec2, pos2};
use pdfcer_gui_align::pdfcer_align::{
    AlignOptions, Axis, Fill, GridShape, GripPoint, HandleSpot, Place, Point, PointTarget,
    Reference, Spot, Spread,
};
use pdfcer_gui_align::{
    AlignIcon, CycleChoice, HandleClick, HandleColors, HandleOutcome, Host, OrderChoice,
    PanelAction, PanelForm, PanelView, RingShape, RingSource, ghost_outlines, show, show_handles,
};

/// Draws plain 32×32 buttons and remembers where every control is.
#[derive(Default)]
struct TestHost {
    rects: BTreeMap<&'static str, Rect>,
    tips: BTreeMap<&'static str, (String, bool)>,
}

impl Host for TestHost {
    fn icon_button(
        &mut self,
        ui: &mut Ui,
        icon: AlignIcon,
        tooltip: &str,
        enabled: bool,
        selected: bool,
    ) -> Response {
        self.tips.insert(icon.id(), (tooltip.to_owned(), enabled));
        let button = egui::Button::new("")
            .selected(selected)
            .min_size(Vec2::splat(32.0));
        ui.add_enabled(enabled, button)
    }

    fn published(&mut self, id: &'static str, rect: Rect) {
        let repeat = self.rects.insert(id, rect);
        assert!(repeat.is_none(), "{id} published twice in a frame");
    }
}

struct Rig {
    ctx: egui::Context,
    host: TestHost,
    view: PanelView,
    form: PanelForm,
    width: f32,
    time: f64,
}

impl Rig {
    fn new(view: PanelView, width: f32) -> Self {
        let ctx = egui::Context::default();
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        let mut rig = Self {
            ctx,
            host: TestHost::default(),
            view,
            form: PanelForm::default(),
            width,
            time: 0.0,
        };
        rig.frame(vec![]);
        if !rig.view.point_mode {
            for id in ["ring", "grid", "swap", "untangle"] {
                assert_eq!(rig.click(&format!("section.{id}")), None);
            }
        }
        rig
    }

    fn frame(&mut self, events: Vec<Event>) -> Option<PanelAction> {
        self.time += 0.1;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(self.width, 3000.0),
            )),
            time: Some(self.time),
            events,
            ..RawInput::default()
        };
        let mut action = None;
        let Self {
            ctx,
            host,
            view,
            form,
            ..
        } = self;
        let _ = ctx.run_ui(input, |ui| {
            host.rects.clear();
            host.tips.clear();
            let made = show(ui, host, view, form);
            action = action.take().or(made);
        });
        action
    }

    fn click_at(&mut self, at: Pos2) -> Option<PanelAction> {
        let frames = [
            vec![Event::PointerMoved(at)],
            press(at, true, Modifiers::NONE),
            press(at, false, Modifiers::NONE),
            vec![Event::PointerGone],
            vec![],
        ];
        let made: Vec<_> = frames.into_iter().filter_map(|f| self.frame(f)).collect();
        assert!(made.len() <= 1, "{made:?}");
        made.into_iter().next()
    }

    fn click(&mut self, id: &str) -> Option<PanelAction> {
        let rect = self.host.rects.get(id).copied();
        self.click_at(rect.unwrap_or_else(|| panic!("{id} is not shown")).center())
    }
}

fn press(at: Pos2, pressed: bool, modifiers: Modifiers) -> Vec<Event> {
    vec![Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    }]
}

fn busy_view() -> PanelView {
    PanelView {
        selected: 4,
        text_selected: 3,
        has_page: true,
        has_drawing: true,
        can_turn: true,
        selected_ellipses: 1,
        page_center: Point::new(300.0, 400.0),
        unit_label: "mm",
        points_per_unit: 72.0 / 25.4,
        ..PanelView::default()
    }
}

fn point_view(points_selected: usize) -> PanelView {
    PanelView {
        point_mode: true,
        points_selected,
        ..PanelView::default()
    }
}

#[test]
fn every_align_button_fires_its_action() {
    let mut rig = Rig::new(busy_view(), 300.0);
    let reference = Reference::First;
    rig.form.reference = reference;
    rig.frame(vec![]);
    use Place::{After, Before, End, Mid, Start};
    for (id, x, y) in [
        ("al-left", Some(Start), None),
        ("al-center-x", Some(Mid), None),
        ("al-right", Some(End), None),
        ("al-before", Some(Before), None),
        ("al-after", Some(After), None),
        ("al-top", None, Some(Start)),
        ("al-center-y", None, Some(Mid)),
        ("al-bottom", None, Some(End)),
        ("al-above", None, Some(Before)),
        ("al-below", None, Some(After)),
        ("al-center", Some(Mid), Some(Mid)),
    ] {
        let wanted = PanelAction::Align(AlignOptions {
            x,
            y,
            reference,
            as_group: false,
        });
        assert_eq!(rig.click(id), Some(wanted), "{id}");
    }
    for (id, axis) in [("al-baseline", Axis::Y), ("al-text-x", Axis::X)] {
        let wanted = PanelAction::AlignText { axis, reference };
        assert_eq!(rig.click(id), Some(wanted));
    }
    assert_eq!(rig.click("handles"), Some(PanelAction::SetHandles(true)));
    rig.view.handles_on = true;
    assert_eq!(rig.click("handles"), Some(PanelAction::SetHandles(false)));
}

#[test]
fn every_spacing_button_fires_its_action() {
    let mut rig = Rig::new(busy_view(), 300.0);
    for (id, axis, how) in [
        ("sp-left", Axis::X, Spread::Spots(Spot::Start)),
        ("sp-mid-x", Axis::X, Spread::Spots(Spot::Mid)),
        ("sp-right", Axis::X, Spread::Spots(Spot::End)),
        ("sp-gap-x", Axis::X, Spread::Gaps(None)),
        ("sp-top", Axis::Y, Spread::Spots(Spot::Start)),
        ("sp-mid-y", Axis::Y, Spread::Spots(Spot::Mid)),
        ("sp-bottom", Axis::Y, Spread::Spots(Spot::End)),
        ("sp-gap-y", Axis::Y, Spread::Gaps(None)),
    ] {
        let wanted = PanelAction::Distribute { axis, how };
        assert_eq!(rig.click(id), Some(wanted), "{id}");
    }
    for (id, axis) in [("sp-text-x", Axis::X), ("sp-baseline", Axis::Y)] {
        assert_eq!(rig.click(id), Some(PanelAction::DistributeText { axis }));
    }
    assert_eq!(rig.click("space.use-gap"), None);
    let how = Spread::Gaps(Some(10.0));
    let wanted = PanelAction::Distribute { axis: Axis::X, how };
    assert_eq!(rig.click("sp-gap-x"), Some(wanted));
}

#[test]
fn untangle_and_swap_buttons_fire() {
    let mut rig = Rig::new(busy_view(), 300.0);
    let (gap_x, gap_y) = (6.0, 6.0);
    let separate = PanelAction::Separate { gap_x, gap_y };
    assert_eq!(rig.click("un-separate"), Some(separate));
    assert_eq!(rig.click("un-even"), Some(PanelAction::EvenOut));
    for (id, cycle) in [
        ("sw-picked", CycleChoice::Selection),
        ("sw-stack", CycleChoice::Stacking),
        ("sw-clock", CycleChoice::Clockwise),
    ] {
        assert_eq!(rig.click(id), Some(PanelAction::Exchange(cycle)));
    }
    for along_x in [true, false] {
        let along_y = true;
        let wanted = PanelAction::Randomize { along_x, along_y };
        assert_eq!(rig.click("sw-shuffle"), Some(wanted));
        rig.click(if along_x {
            "shuffle.across"
        } else {
            "shuffle.down"
        });
    }
    assert_eq!(rig.click("sw-shuffle"), None);
    let tip = &rig.host.tips["sw-shuffle"].0;
    assert_eq!(tip.lines().last(), Some("Tick Across or Down first."));
}

#[test]
fn grid_controls_reach_the_action() {
    let mut rig = Rig::new(busy_view(), 300.0);
    for id in [
        "grid.rows",
        "grid.order.stack",
        "grid.fill.columns",
        "grid.cell.2",
        "grid.same-widths",
        "grid.same-heights",
        "grid.fit",
    ] {
        assert_eq!(rig.click(id), None, "{id}");
    }
    assert!(!rig.host.rects.contains_key("grid.gap-x"));
    let Some(PanelAction::Grid { order, options }) = rig.click("gr-apply") else {
        panic!("no grid");
    };
    assert_eq!(order, OrderChoice::Stacking);
    assert_eq!(options.shape, GridShape::Rows(3));
    assert_eq!(options.fill, Fill::ByColumn);
    assert_eq!((options.cell_x, options.cell_y), (Spot::End, Spot::Start));
    assert!(options.same_widths && options.same_heights);
}

#[test]
fn ring_from_numbers() {
    let mut rig = Rig::new(busy_view(), 300.0);
    let Some(PanelAction::Ring {
        shape: RingShape::Numbers(e),
        order,
        sweep,
        ..
    }) = rig.click("ri-apply")
    else {
        panic!("no ring");
    };
    assert_eq!(e.center, Point::new(300.0, 400.0));
    assert_eq!((e.rx, e.ry), (150.0, 150.0));
    assert_eq!(order, OrderChoice::Selection);
    assert!((sweep - std::f64::consts::TAU).abs() < 1e-12);
}

#[test]
fn ring_from_an_ellipse() {
    let mut rig = Rig::new(busy_view(), 300.0);
    for id in ["full-turn", "grip.text", "follow", "ellipse"] {
        assert_eq!(rig.click(&format!("ring.{id}")), None, "{id}");
    }
    assert_eq!(rig.form.ring.source, RingSource::SelectedEllipse);
    let Some(PanelAction::Ring {
        shape,
        grip,
        follow,
        sweep,
        ..
    }) = rig.click("ri-apply")
    else {
        panic!("no ring");
    };
    assert_eq!(shape, RingShape::SelectedEllipse);
    assert_eq!((grip, follow), (GripPoint::TextAnchor, true));
    assert!((sweep - std::f64::consts::PI).abs() < 1e-12);
}

#[test]
fn ring_center_can_go_back_to_the_page() {
    let mut rig = Rig::new(busy_view(), 300.0);
    rig.form.ring.center = Some(Point::new(1.0, 2.0));
    rig.frame(vec![]);
    rig.click("ring.page-center");
    assert_eq!(rig.form.ring.center, None);
}

#[test]
fn point_buttons_fire() {
    let mut rig = Rig::new(point_view(4), 260.0);
    assert!(!rig.host.rects.contains_key("al-left"));
    rig.click("points.last");
    let to = PointTarget::Last;
    for (id, axis) in [("pt-level", Axis::Y), ("pt-plumb", Axis::X)] {
        assert_eq!(rig.click(id), Some(PanelAction::LineUpPoints { axis, to }));
    }
    for (id, axis) in [("pt-space-x", Axis::X), ("pt-space-y", Axis::Y)] {
        assert_eq!(rig.click(id), Some(PanelAction::SpacePoints { axis }));
    }
}

#[test]
fn disabled_buttons_do_nothing_and_say_why() {
    let empty = PanelView {
        selected: 0,
        text_selected: 1,
        selected_ellipses: 0,
        ..busy_view()
    };
    for mut rig in [Rig::new(empty, 300.0), Rig::new(point_view(1), 300.0)] {
        let shown: Vec<&str> = rig.host.tips.keys().copied().collect();
        assert!(shown.len() >= 4);
        for id in shown {
            let (tip, enabled) = rig.host.tips[id].clone();
            assert!(!enabled && tip.contains('\n'), "{id}: {tip}");
            assert_eq!(rig.click(id), None, "{id}");
        }
    }
}

#[test]
fn every_icon_appears_in_the_panel() {
    let objects = Rig::new(busy_view(), 300.0);
    let points = Rig::new(point_view(4), 300.0);
    for icon in AlignIcon::ALL {
        let id = icon.id();
        let seen = objects.host.tips.contains_key(id) || points.host.tips.contains_key(id);
        assert!(seen, "{id}");
    }
}

#[test]
fn match_to_drop_down_picks_and_blocks() {
    let view = PanelView {
        has_drawing: false,
        ..busy_view()
    };
    let mut rig = Rig::new(view, 300.0);
    rig.click("align.match-to");
    rig.click("match.page");
    assert_eq!(rig.form.reference, Reference::Page);
    rig.click("align.match-to");
    rig.click("match.drawing");
    assert_eq!(rig.form.reference, Reference::Page);
}

#[test]
fn vanished_page_disables_without_switching() {
    let mut rig = Rig::new(busy_view(), 300.0);
    rig.form.reference = Reference::Page;
    rig.view.has_page = false;
    rig.frame(vec![]);
    assert_eq!(rig.click("al-left"), None);
    assert_eq!(rig.form.reference, Reference::Page);
}

#[test]
fn moving_as_one_piece_is_dropped_when_unavailable() {
    let mut rig = Rig::new(busy_view(), 300.0);
    rig.form.as_group = true;
    rig.frame(vec![]);
    for (reference, expected) in [(Reference::Selection, false), (Reference::Page, true)] {
        rig.form.reference = reference;
        rig.frame(vec![]);
        match rig.click("al-left") {
            Some(PanelAction::Align(o)) => assert_eq!(o.as_group, expected),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn small_selection_keeps_the_column_count() {
    let view = PanelView {
        selected: 2,
        ..busy_view()
    };
    let mut rig = Rig::new(view, 300.0);
    match rig.click("gr-apply") {
        Some(PanelAction::Grid { options, .. }) => {
            assert_eq!(options.shape, GridShape::Columns(2));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(rig.form.grid.count, 3);
}

#[test]
fn form_is_unchanged_by_display_in_other_units() {
    let mut rig = Rig::new(busy_view(), 300.0);
    let before = rig.form.clone();
    for _ in 0..5 {
        rig.frame(vec![]);
    }
    assert_eq!(rig.form, before);
    assert_eq!(before, PanelForm::default());
}

#[test]
fn nothing_overflows_narrow_panels() {
    for width in [260.0, 320.0] {
        for view in [busy_view(), point_view(4)] {
            let mut rig = Rig::new(view, width);
            rig.form.ring.full_turn = false;
            rig.frame(vec![]);
            rig.frame(vec![]);
            for (id, rect) in &rig.host.rects {
                let inside = rect.left() >= 0.0 && rect.right() <= width;
                assert!(inside, "{id} {rect:?} in {width}");
                assert!(rect.width() > 0.0 && rect.height() > 0.0, "{id}");
            }
        }
    }
}

#[test]
fn icon_rows_stay_on_one_line_at_260() {
    let rig = Rig::new(busy_view(), 260.0);
    let y = |id: &str| rig.host.rects[id].center().y;
    assert_eq!(y("al-left"), y("al-after"));
    assert_eq!(y("sp-left"), y("sp-gap-x"));
}

#[test]
fn bundled_text_host_also_fits() {
    let ctx = egui::Context::default();
    let mut form = PanelForm::default();
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(260.0, 3000.0));
    for _ in 0..3 {
        let input = RawInput {
            screen_rect: Some(screen),
            ..RawInput::default()
        };
        let _ = ctx.run_ui(input, |ui| {
            let mut host = pdfcer_gui_align::TextHost;
            assert!(show(ui, &mut host, &busy_view(), &mut form).is_none());
            assert!(ui.min_rect().right() <= 260.0);
        });
    }
}

const SELECTION: Rect = Rect {
    min: pos2(100.0, 100.0),
    max: pos2(300.0, 200.0),
};

fn handles_frame(
    ctx: &egui::Context,
    selection: Rect,
    modifiers: Modifiers,
    events: Vec<Event>,
) -> (HandleOutcome, usize) {
    let mut outcome = HandleOutcome::default();
    let mut host = TestHost::default();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::splat(500.0))),
        modifiers,
        events,
        ..RawInput::default()
    };
    let _ = ctx.run_ui(input, |ui| {
        host.rects.clear();
        let colors = HandleColors::new(
            ui.visuals().window_fill,
            ui.visuals().hyperlink_color,
            ui.visuals().window_fill,
        );
        outcome = show_handles(ui, &mut host, selection, &colors);
        ghost_outlines(ui.painter(), &[selection, Rect::NOTHING], &colors);
    });
    (outcome, host.rects.len())
}

#[test]
fn handles_hover_and_click() {
    for (spot, at, shift) in [
        (HandleSpot::Left, pos2(103.0, 152.0), false),
        (HandleSpot::BottomRight, pos2(300.0, 200.0), true),
        (HandleSpot::Center, pos2(200.0, 150.0), false),
    ] {
        let keys = if shift {
            Modifiers::SHIFT
        } else {
            Modifiers::NONE
        };
        let ctx = egui::Context::default();
        let run = |events| handles_frame(&ctx, SELECTION, keys, events);
        assert_eq!(run(vec![]), (HandleOutcome::default(), 9));
        run(vec![Event::PointerMoved(at)]);
        let hover = run(vec![]).0;
        assert_eq!((hover.hovered, hover.clicked), (Some(spot), None));
        assert_eq!(run(press(at, true, keys)).0.clicked, None);
        let done = run(press(at, false, keys)).0;
        assert_eq!(done.clicked, Some(HandleClick { spot, shift }));
    }
}

#[test]
fn corner_of_a_handles_square_is_not_a_hit() {
    let ctx = egui::Context::default();
    let keys = Modifiers::NONE;
    let run = |events| handles_frame(&ctx, SELECTION, keys, events);
    let at = pos2(109.0, 109.0);
    run(vec![]);
    run(vec![Event::PointerMoved(at)]);
    run(press(at, true, keys));
    let (done, _) = run(press(at, false, keys));
    assert_eq!(done, HandleOutcome::default());
}

#[test]
fn dragging_a_handle_does_nothing() {
    let ctx = egui::Context::default();
    let keys = Modifiers::NONE;
    let run = |events| handles_frame(&ctx, SELECTION, keys, events).0.clicked;
    let (from, to) = (pos2(100.0, 150.0), pos2(200.0, 150.0));
    run(vec![Event::PointerMoved(from)]);
    run(press(from, true, keys));
    run(vec![Event::PointerMoved(to)]);
    assert_eq!(run(press(to, false, keys)), None);
}

#[test]
fn an_empty_selection_box_draws_no_handles() {
    let ctx = egui::Context::default();
    let (outcome, count) = handles_frame(&ctx, Rect::NOTHING, Modifiers::NONE, vec![]);
    assert_eq!((outcome, count), (HandleOutcome::default(), 0));
}
