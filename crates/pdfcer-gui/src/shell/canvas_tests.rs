//! Canvas tests that read the shipped shell manifest or menu document,
//! which the app crate defines.

mod textsel_gate {
    use crate::app::modes::Capabilities;
    use pdfcer_gui_canvas::textsel::gate::takes_the_press;
    use pdfcer_gui_canvas::tool::CanvasTool;

    use pdfcer_gui_textedit::TextEditKind;

    /// **The caret tool is not a sweep tool**, in every mode.
    #[test]
    fn the_caret_tool_never_takes_the_press_for_a_text_sweep() {
        for mode in ["read", "review", "edit"] {
            for kind in [TextEditKind::Edit, TextEditKind::Add] {
                assert!(
                    !takes_the_press(CanvasTool::TextEdit(kind), caps_for(mode)),
                    "{mode}: an armed {kind:?} caret must not be read as a text sweep"
                );
            }
        }
    }

    /// The gate's three shipped answers, from the manifest the product actually
    /// ships rather than from hand-built capabilities.
    fn caps_for(mode: &str) -> Capabilities {
        Capabilities::for_mode(Some(&crate::shell::manifest::built_in()), Some(mode))
    }

    // =======================================================================
    // The mode gate — this module's header
    // =======================================================================

    /// **Read and Review select text; Edit selects content.**
    #[test]
    fn a_press_means_text_exactly_where_it_cannot_mean_content() {
        assert!(
            takes_the_press(CanvasTool::Select, caps_for("read")),
            "Read is measured against a reader that selects text"
        );
        assert!(
            takes_the_press(CanvasTool::Select, caps_for("review")),
            "Review cannot select content either, so its select tool is free"
        );
        assert!(
            !takes_the_press(CanvasTool::Select, caps_for("edit")),
            "Edit's primary button is already the content marquee"
        );
    }

    /// **With the SELECT tool, text and content can never both be
    /// available** — the exclusive-or, unchanged by the arrival of the text
    /// tool.
    #[test]
    fn the_two_selections_are_mutually_exclusive_under_the_select_tool() {
        for markup in [false, true] {
            for measure in [false, true] {
                for content in [false, true] {
                    let caps = Capabilities {
                        edit_content: content,
                        author_markup: markup,
                        author_measure: measure,
                    };
                    assert_ne!(
                        takes_the_press(CanvasTool::Select, caps),
                        crate::app::modes::capability::content_gesture(caps),
                        "exactly one of text and content may own the press: {caps:?}"
                    );
                }
            }
        }
    }

    /// **The armed text tool takes the press in EVERY mode — Edit included,
    /// which is the whole reason it exists.**
    #[test]
    fn the_armed_text_tool_takes_the_press_in_every_mode() {
        for markup in [false, true] {
            for measure in [false, true] {
                for content in [false, true] {
                    let caps = Capabilities {
                        edit_content: content,
                        author_markup: markup,
                        author_measure: measure,
                    };
                    assert!(
                        takes_the_press(CanvasTool::Text, caps),
                        "the text tool authors nothing, so no capability may refuse it: {caps:?}"
                    );
                }
            }
        }
        for mode in ["read", "review", "edit"] {
            assert!(
                takes_the_press(CanvasTool::Text, caps_for(mode)),
                "`{mode}` must sweep text with the text tool armed"
            );
        }
        // …and the select tool in Edit is untouched, which is the half a
        // permissive build would break: arming Text must not have widened the
        // *un-armed* rule.
        assert!(
            !takes_the_press(CanvasTool::Select, caps_for("edit")),
            "Edit's primary button is still the content marquee when nothing is armed"
        );
    }

    /// An armed **authoring** tool keeps its own press, in every mode. A markup
    /// or measure tool is armed *deliberately*, and handing its press to a text
    /// selection would be the tool arming and then doing nothing — the
    /// *"visible control, silently inert"* failure, wearing a crosshair.
    #[test]
    fn an_armed_authoring_tool_is_not_a_text_gesture() {
        use pdfcer_gui_annots::markup::MarkupKind;
        use pdfcer_gui_measure::measure::MeasureKind;
        let read = caps_for("read");
        assert!(!takes_the_press(
            CanvasTool::Markup(MarkupKind::Rectangle),
            read
        ));
        assert!(!takes_the_press(
            CanvasTool::Measure(MeasureKind::Linear),
            read
        ));
        assert!(
            !takes_the_press(CanvasTool::Hand, read),
            "the hand pans; `canvas::interact` hands the gesture machine a blank frame for it"
        );
    }
}

mod textedit_keys {
    #[test]
    fn the_built_in_table_matches_the_shell_keymap() {
        let shell = crate::shell::manifest::built_in();
        let live = shell.keymap.expect("the built-in shell has a keymap");
        for (chord, id) in pdfcer_gui_textedit::draftkeys::BUILT_IN {
            assert_eq!(
                live.get(chord),
                Some(id),
                "{chord} is not `{id}` in the shell"
            );
        }
    }
}

mod tool_arming {
    use crate::app::modes::Capabilities;
    use egui::{Context, Event, RawInput};
    use pdfcer_gui_canvas::tool::{CanvasTool, active, store_capabilities};

    /// **A finger pans in Read; a mouse still sweeps text, and Review keeps
    /// its select tool under a finger.**
    #[test]
    fn a_finger_borrows_the_hand_only_where_nothing_is_authored() {
        let manifest = crate::shell::manifest::built_in();
        let finger = || RawInput {
            events: vec![Event::Touch {
                device_id: egui::TouchDeviceId(1),
                id: egui::TouchId(1),
                phase: egui::TouchPhase::Start,
                pos: egui::pos2(10.0, 10.0),
                force: None,
            }],
            ..RawInput::default()
        };
        for (mode, touched, expected) in [
            ("read", true, CanvasTool::Hand),
            ("read", false, CanvasTool::Select),
            ("review", true, CanvasTool::Select),
        ] {
            let ctx = Context::default();
            store_capabilities(&ctx, Capabilities::for_mode(Some(&manifest), Some(mode)));
            ctx.begin_pass(if touched {
                finger()
            } else {
                RawInput::default()
            });
            assert_eq!(active(&ctx), expected, "{mode}, touched={touched}");
            let _ = ctx.end_pass();
        }
    }
}

mod annotnodes {
    /// **THE COUPLING THIS FEATURE HANGS ON, asserted rather than trusted.**
    #[test]
    fn the_points_tool_arms_wherever_a_markup_shape_can_be_authored() {
        let shell = crate::shell::manifest::built_in();
        for mode in shell.modes() {
            let caps = crate::app::modes::Capabilities::for_mode(Some(&shell), Some(&mode.id));
            if !caps.author_markup {
                continue;
            }
            let mode = &mode.id;
            assert!(
                caps.edit_content || caps.author_measure,
                "{mode:?} may author markup and cannot arm the Points tool, so adding or removing a \
                 node of a comment shape is unreachable there. Widen BOTH copies of the predicate — \
                 `canvas::tool::arm::retire_forbidden`'s Node arm AND \
                 `app::dispatch::navigate`'s `view.tool_node` arm — or they will disagree and the \
                 tool will arm and retire on consecutive frames."
            );
        }
    }
}

mod canvas_menus {
    use pdfcer_gui_canvas::menus::CanvasMenu;

    /// Every menu the canvas attaches is defined by the shipped menu document.
    #[test]
    fn every_attached_canvas_menu_is_defined() {
        let menus = crate::shell::menus::built_in();
        for menu in [
            CanvasMenu::Object,
            CanvasMenu::Markup,
            CanvasMenu::Dimension,
            CanvasMenu::Snapshot,
            CanvasMenu::Empty,
        ] {
            assert!(
                menus.get(menu.context_id()).is_some(),
                "`{}` is attached by the canvas and defined by no menu",
                menu.context_id()
            );
        }
    }
}
