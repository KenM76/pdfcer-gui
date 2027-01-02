//! The parser half of `preferences.txt`: `Prefs::parse` asks these in turn, one
//! group of keys each, and the last hands an unclaimed key to the families.

use super::*;

pub(super) fn parse_keys_2(
    prefs: &mut Prefs,
    key: &str,
    value: &str,
    line: usize,
    notes: &mut Vec<PrefNote>,
) {
    match key {
        // ui-text-exempt: a file KEY, matched literally.
        // Trimmed, like its neighbour and for a related reason: a
        // path with a trailing space is a path that does not exist, and
        // the failure would present as "the setting does nothing".
        // `resolve` trims again at the point of use, because this file
        // is not the only way the value arrives.
        "acrobat_path" => prefs.acrobat_path = value.trim().to_owned(),
        // ui-text-exempt: a file KEY, matched literally.
        // Trimmed for its neighbour's reason exactly: a path with a
        // trailing space is a path that does not exist, and the failure
        // presents as "the trust setting does nothing" rather than as
        // "that file is not there". `pdfcer_gui_trust::locate` trims again,
        // because this file is not the only way the value arrives.
        "acrobat_trust_store_path" => {
            prefs.acrobat_trust_store_path = value.trim().to_owned();
        }
        // ui-text-exempt: a file KEY, matched literally.
        // A REPEATED key: every occurrence appends. That is why this
        // arm pushes where every other arm assigns, and it is the one
        // place the file's grammar is not "one key, one value".
        // `fonts::add` applies the cap and the duplicate rule, so a
        // hand-edited file with twenty entries is bounded the same way
        // the picker is.
        "font_folder" => {
            if let Some(path) = fonts::parse_one(value) {
                fonts::add(&mut prefs.font_folders, &path);
            }
        }
        // ui-text-exempt: a file KEY, parsed out of preferences.txt.
        "use_os_fonts" => match value.trim() {
            // ui-text-exempt: file VALUES, parsed not displayed.
            "true" => prefs.use_os_fonts = true,
            "false" => prefs.use_os_fonts = false,
            // Reported rather than silently defaulted, and it keeps
            // the operator's OLD value: a hand-edited `use_os_fonts =
            // yes` is somebody trying to switch it ON, and a parser
            // that answered by turning it off would be the opposite of
            // what they wrote, with no sentence anywhere.
            _ => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "max_zoom_percent" => match value.parse::<f32>() {
            Ok(pct) if pct.is_finite() => {
                let clamped = pct.clamp(MIN_MAX_ZOOM_PERCENT, MAX_MAX_ZOOM_PERCENT);
                if (clamped - pct).abs() > f32::EPSILON {
                    notes.push(PrefNote::Clamped {
                        key: key.to_owned(),
                        value: value.to_owned(),
                        line,
                    });
                }
                prefs.max_zoom_percent = clamped;
            }
            // A non-finite value is a BadValue rather than a clamp.
            // `inf` would propagate into a scroll extent and blank the
            // canvas, and reporting it as "clamped" would imply the
            // operator wrote something reasonable.
            _ => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        _ => parse_keys_3(prefs, key, value, line, notes),
    }
}

pub(super) fn parse_keys_3(
    prefs: &mut Prefs,
    key: &str,
    value: &str,
    line: usize,
    notes: &mut Vec<PrefNote>,
) {
    match key {
        // ui-text-exempt: a file KEY, parsed out of preferences.txt.
        //
        // Refused rather than defaulted, which is `use_os_fonts`'
        // posture above and for its reason: somebody who hand-edited a
        // colour and mistyped it was trying to change it, and answering
        // with magenta would be the one outcome they did not ask for.
        // They keep what they had and get a note naming the line.
        "ocr_layer_colour" => match ocrlayer::parse(value) {
            Some(rgb) => prefs.ocr_layer_colour = rgb,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "deskew_min_confidence" => match value.parse::<u8>() {
            Ok(v) if v <= 100 => prefs.deskew_min_confidence = v,
            _ => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "zoom_settle_ms" => match value.parse::<u64>() {
            Ok(ms) => {
                let clamped = ms.clamp(MIN_SETTLE_MS, MAX_SETTLE_MS);
                if clamped != ms {
                    notes.push(PrefNote::Clamped {
                        key: key.to_owned(),
                        value: value.to_owned(),
                        line,
                    });
                }
                prefs.zoom_settle_ms = clamped;
            }
            Err(_) => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        _ => parse_keys_4(prefs, key, value, line, notes),
    }
}

pub(super) fn parse_keys_4(
    prefs: &mut Prefs,
    key: &str,
    value: &str,
    line: usize,
    notes: &mut Vec<PrefNote>,
) {
    match key {
        "ui_scale" => match value.parse::<f32>() {
            // `is_finite` first, and it is not defensive padding.
            // `"nan"` and `"inf"` both parse successfully as `f32`, so
            // without this a hand-edited `ui_scale = nan` would reach
            // `normalise_ui_scale`, where `clamp` propagates NaN rather
            // than rejecting it — and a NaN zoom factor is a window
            // that draws nothing. It is reported as a bad value, which
            // is what it is, rather than clamped to an end the operator
            // did not name.
            Ok(raw) if raw.is_finite() => {
                let scale = chrome::normalise_ui_scale(raw);
                // Reported when the file's value is not one the control
                // can produce — see `normalise_ui_scale` on why the
                // rounding happens at all. The epsilon is a tenth of a
                // step, comfortably finer than any difference that
                // matters and coarse enough that float noise from the
                // round trip does not raise a note on a clean file.
                if (scale - raw).abs() > UI_SCALE_STEP / 10.0 {
                    notes.push(PrefNote::Clamped {
                        key: key.to_owned(),
                        value: value.to_owned(),
                        line,
                    });
                }
                prefs.ui_scale = scale;
            }
            _ => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "reopen_where_left" => match opening::bool_from_key(value) {
            Some(on) => prefs.reopen_where_left = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "remember_tab_mode" => match opening::bool_from_key(value) {
            Some(on) => prefs.remember_tab_mode = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "colour_icons" => match opening::bool_from_key(value) {
            Some(on) => prefs.colour_icons = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        _ => parse_keys_5(prefs, key, value, line, notes),
    }
}

pub(super) fn parse_keys_5(
    prefs: &mut Prefs,
    key: &str,
    value: &str,
    line: usize,
    notes: &mut Vec<PrefNote>,
) {
    match key {
        // An unreadable token leaves the DEFAULT in place and is
        // REPORTED, exactly as every sibling arm does. Swallowing it
        // silently was the first version and was wrong: a token this
        // build cannot read is either a file from a newer build or a
        // hand-edit with a typo, and both are worth a note. The load
        // still succeeds, so one bad line never costs the operator
        // every other setting in the file.
        "paste_chords" => match PasteChords::from_key(value) {
            Some(o) => prefs.paste_chords = o,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        // O80. The absent key and the present-but-unparseable key
        // are different: absent leaves `None` (he has not said), and
        // a bad value is a note, exactly as every other key here does
        // it — a typo in a hand-edited file must not silently become
        // a preference.
        // ui-text-exempt: a file KEY, parsed out of preferences.txt.
        "ocr_engine" => match pdfcer_gui_ocr::ocr::EngineId::from_key(value) {
            Some(e) => prefs.ocr_engine = Some(e),
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        // ui-text-exempt: a file KEY, parsed out of preferences.txt.
        "sign_timestamp_server" => {
            prefs.sign_timestamp_server = (!value.is_empty()).then(|| value.to_owned());
        }
        "default_page_display" => match crate::pagedisplay::PageDisplay::from_id(value) {
            Some(d) => prefs.default_page_display = Some(d),
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        // `opening::bool_from_key`, which is the file's existing
        // vocabulary — `true`/`false` and nothing else. A key that also
        // accepted `yes` would be a second dialect in one file, and the
        // strictness is deliberate: that function's own header records
        // why a lenient reading here is worse than a reported bad
        // value.
        "shade_form_fields" => match opening::bool_from_key(value) {
            Some(on) => prefs.shade_form_fields = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "wheel_paging" => match WheelPaging::from_key(value) {
            Some(w) => prefs.wheel_paging = w,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        _ => parse_keys_6(prefs, key, value, line, notes),
    }
}

pub(super) fn parse_keys_6(
    prefs: &mut Prefs,
    key: &str,
    value: &str,
    line: usize,
    notes: &mut Vec<PrefNote>,
) {
    match key {
        "remote_control" => match RemoteControl::from_key(value) {
            Some(r) => prefs.remote_control = r,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "opening_fit" => match OpeningFit::from_key(value) {
            Some(f) => prefs.opening_fit = f,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        // The three overlays share one parse shape and differ only in
        // which field they land in, so the destination is picked first
        // and the reading is written once. Three near-identical arms is
        // how the fourth overlay gets a subtly different parser.
        // O70. Its own arm rather than joining the three-key arm
        // below, because it is not one of the three overlays and a
        // reader meeting it inside that pattern would go looking for a
        // fourth chrome field.
        "smart_select" => match opening::bool_from_key(value) {
            Some(on) => prefs.smart_select = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "text_chunks" => match opening::bool_from_key(value) {
            Some(on) => prefs.text_chunks = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "open_paragraphs" => match opening::bool_from_key(value) {
            Some(on) => prefs.open_paragraphs = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "find_zoom_on_jump" => match opening::bool_from_key(value) {
            Some(on) => prefs.find_zoom_on_jump = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        // ui-text-exempt: a file KEY, matched literally.
        // O180, 2026-09-12. Its own arm for its neighbour's reason.
        "find_trim_query" => match opening::bool_from_key(value) {
            Some(on) => prefs.find_trim_query = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        _ => parse_keys_7(prefs, key, value, line, notes),
    }
}

pub(super) fn parse_keys_7(
    prefs: &mut Prefs,
    key: &str,
    value: &str,
    line: usize,
    notes: &mut Vec<PrefNote>,
) {
    match key {
        // ui-text-exempt: a file KEY, matched literally.
        // O173, 2026-09-10. Its own arm for its neighbour's reason: it
        // belongs to no key family, and a reader meeting it inside a
        // shared pattern would go looking for the family it does not
        // have. A bad value is a note rather than a silent `false`,
        // because silently suppressing a question is indistinguishable
        // from never having had one.
        "ask_default_app" => match opening::bool_from_key(value) {
            Some(on) => prefs.ask_default_app = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "page_previews" => match opening::bool_from_key(value) {
            Some(on) => prefs.page_previews = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        // Parsed, NOT clamped here, and that is deliberate. A
        // hand-edited 5 ms is a legal `u64` and an illegal budget;
        // clamping it at the parse would make the file disagree
        // with itself silently on the next write. The single place
        // that decides what a number MEANS is
        // `thumbnails::budget_from_millis`, which the startup seed
        // and the control both go through. `0` reaches it intact
        // because `0` is the operator's instruction, not an
        // out-of-range value.
        "page_preview_budget_ms" => match value.parse::<u64>() {
            Ok(ms) => prefs.page_preview_budget_ms = ms,
            Err(_) => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "ribbon_auto_hide" => match opening::bool_from_key(value) {
            Some(on) => prefs.ribbon_auto_hide = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "ribbon_tabs_show" | "dock_tabs_show" => match crate::tabface::from_key(value) {
            Some(f) if key == "ribbon_tabs_show" => prefs.ribbon_tab_face = f,
            Some(f) => prefs.dock_tab_face = f,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        "rail_auto_hide" => match opening::bool_from_key(value) {
            Some(on) => prefs.rail_auto_hide = on,
            None => notes.push(PrefNote::BadValue {
                key: key.to_owned(),
                value: value.to_owned(),
                line,
            }),
        },
        _ => parse_keys_8(prefs, key, value, line, notes),
    }
}

pub(super) fn parse_keys_8(
    prefs: &mut Prefs,
    key: &str,
    value: &str,
    line: usize,
    notes: &mut Vec<PrefNote>,
) {
    match key {
        "show_rulers" | "show_grid" | "show_guides" => {
            let target = match key {
                "show_rulers" => &mut prefs.chrome.rulers,
                "show_grid" => &mut prefs.chrome.grid,
                // Exhaustive by the arm's own pattern; the compiler
                // cannot see that, and a `_` here would silently absorb
                // a fourth overlay added to the pattern above and never
                // given a field.
                _ => &mut prefs.chrome.guides,
            };
            match opening::bool_from_key(value) {
                Some(on) => *target = on,
                None => notes.push(PrefNote::BadValue {
                    key: key.to_owned(),
                    value: value.to_owned(),
                    line,
                }),
            }
        }
        // The print group — thirteen keys, delegated whole.
        //
        // ⚠ This is the ONE family whose parser is not an arm in this
        // match, and the reason is the rule this file's header states
        // rather than an exception to it: the parser and the writer
        // must stay together, and for this group they live together in
        // `printing.rs` beside the type, its defaults and its token
        // vocabulary. Adding a print preference is still one edit to
        // one file. See `printing::parse_key`'s own header for the
        // full argument.
        //
        // The `_` arm below is reached only when this returns
        // `NotMine`, so an unknown key is still reported exactly once
        // and a bad print value is reported against its own key rather
        // than as a spelling mistake.
        //
        //
        //
        // ⚠ The chain is ORDER-INSENSITIVE and must stay that way. No
        // two families claim a key, so which one is asked first cannot
        // change an outcome -- and the moment that stops being true the
        // file has two keys with one spelling, which is a defect in the
        // vocabulary rather than in this chain. ⇒ If a family is ever
        // added whose keys could collide, give it a prefix, not a
        // position.
        _ => {
            let outcome = families::parse_key(prefs, key, value);
            match outcome {
                printing::KeyOutcome::Accepted => {}
                printing::KeyOutcome::BadValue => notes.push(PrefNote::BadValue {
                    key: key.to_owned(),
                    value: value.to_owned(),
                    line,
                }),
                printing::KeyOutcome::NotMine => notes.push(PrefNote::UnknownKey {
                    key: key.to_owned(),
                    line,
                }),
            }
        }
    }
}
