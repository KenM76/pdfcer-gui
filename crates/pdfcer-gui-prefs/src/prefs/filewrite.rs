//! The writer half of `preferences.txt`: `Prefs::write_to_string` calls these
//! in file order, each appending one run of key blocks.

use super::*;

impl Prefs {
    pub(super) fn write_part_1(&self, out: &mut String) {
        out.push_str(
            "# pdfcer display preferences\n\
             #\n\
             # How pdfcer draws, as distinct from how it reads and writes PDFs —\n\
             # those live in settings.txt beside this file. Plain text, one\n\
             # `key = value` per line, # for comments. An unknown key is reported\n\
             # and kept, not deleted, and a value pdfcer cannot read falls back for\n\
             # that key alone.\n\
             #\n\
             # KEEP THIS FOLDER when you update pdfcer.\n\
             \n\
             # How sharply a page is drawn: faster | normal | sharper\n\
             # faster  = three quarter scale. Softer lines, quicker on a big sheet.\n\
             # normal  = one pixel per screen pixel. The shipped answer.\n\
             # sharper = one and a half times. For small text over fine linework.\n",
        );
        // ui-text-exempt: a file KEY, written into preferences.txt and parsed
        // back out of it. Never displayed — the operator meets this setting as
        // "How sharply pages are drawn" in the Settings window.
        out.push_str("render_quality = ");
        out.push_str(self.render_quality.key());
        out.push('\n');
        out.push_str(
            "\n\
             # How far APPLYING A REDACTION may reach beyond the regions you\n\
             # marked, when the same text appears elsewhere in the file:\n\
             #   marked-only     = nowhere. Only what you marked is removed.\n\
             #   hidden-carriers = also the document title, keywords, XMP and\n\
             #                     other entries you cannot see on the page.\n\
             #                     The shipped answer.\n\
             #   whole-document  = also text drawn on pages you did not mark.\n\
             #                     The strongest guarantee, the most\n\
             #                     destructive.\n\
             # Every value REPORTS everything it finds. They differ only in\n\
             # what they are allowed to change.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("redaction_reach = ");
        out.push_str(self.redaction_reach.key());
        out.push('\n');
        out.push_str(
            "\n\
             # How much memory pdfcer may use to remember pages it has already\n\
             # drawn, so that scrolling back to one does not draw it again:\n\
             #   small   = about 190 MB. What pdfcer used before 2026-08-19.\n\
             #   medium  = about 490 MB.\n\
             #   large   = about 980 MB. The shipped answer.\n\
             #   maximum = about 1950 MB. A whole drawing set kept resident.\n\
             # Pages furthest from the one you are looking at are dropped first.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("page_cache = ");
        out.push_str(self.page_cache.key());
        out.push('\n');
        out.push_str(
            "\n\
             # How long a zoom must stop changing before the page is redrawn\n\
             # sharply, in milliseconds. 20 to 1000. Lower feels more immediate\n\
             # and redraws more; higher swallows a whole wheel gesture.\n",
        );
        out.push_str(
            "\n\
             # The highest zoom you can reach, as a percentage. 800 is the\n\
             # shipped default and is what earlier versions allowed.\n\
             #\n\
             # Above roughly 1000% pdfcer stops drawing the whole page and draws\n\
             # only what is on screen, because a whole-page image would exceed\n\
             # what can be rasterized. Panning is free below that point and\n\
             # costs a redraw above it -- so this is also the dial for trying\n\
             # the two out against each other.\n\
             # 10 to 1000000000000.\n",
        );
        out.push_str(&fonts::write_block(&self.font_folders));
        out.push_str(&fonts::write_os_flag(self.use_os_fonts));
    }

    pub(super) fn write_part_2(&self, out: &mut String) {
        // ui-text-exempt: a file KEY, as above.
        out.push_str("max_zoom_percent = ");
        out.push_str(&format_percent(self.max_zoom_percent));
        out.push('\n');
        out.push_str(
            "\n\
             # How long a zoom must stop changing before the page is redrawn\n\
             # sharply, in milliseconds. 20 to 1000. Lower feels more immediate\n\
             # and redraws more; higher swallows a whole wheel gesture.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("zoom_settle_ms = ");
        out.push_str(&self.zoom_settle_ms.to_string());
        out.push('\n');
        out.push_str(
            "\n\
             # How big pdfcer's own menus, buttons and labels are drawn, as a\n\
             # MULTIPLIER on your Windows display setting -- not a replacement\n\
             # for it. 0.8 to 2.0, in steps of 0.05. A value of 1 means exactly\n\
             # what Windows asked for. Changes the program, never the page.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("ui_scale = ");
        // Two decimals: the step is 0.05, so two places represent every value
        // the control can produce exactly and none that it cannot. The default
        // `f32` formatting would write `1` for 1.0 and `1.1500001` for a value
        // that arrived through a slider, and the second of those is a number no
        // operator should have to read in a file they are invited to edit.
        out.push_str(&format!("{:.2}", self.ui_scale));
        out.push('\n');
        out.push_str(
            // ui-text-exempt: file comments, never displayed in the UI.
            "\n\
             # colour_icons: true | false. Whether toolbar icons draw one part\n\
             # in a quiet colour (a green plus, a red cross, a blue arrow).\n\
             # false draws every icon in one colour.\n",
        );
        out.push_str("colour_icons = "); // ui-text-exempt: a file KEY, as above.
        out.push_str(opening::bool_key(self.colour_icons));
        out.push('\n');
        out.push_str(
            // ui-text-exempt: file comments, never displayed in the UI.
            "\n\
             # remember_tab_mode: true | false. Whether each document tab keeps\n\
             # its own Read, Review or Edit mode. false: one mode for all tabs.\n",
        );
        out.push_str("remember_tab_mode = "); // ui-text-exempt: a file KEY, as above.
        out.push_str(opening::bool_key(self.remember_tab_mode));
        out.push('\n');
        out.push_str(
            // ui-text-exempt: file comments, never displayed in the UI.
            "\n\
             # reopen_where_left: true | false. Whether a document opens again at\n\
             # the page, position and zoom it was closed at. false: page 1.\n",
        );
        out.push_str("reopen_where_left = "); // ui-text-exempt: a file KEY, as above.
        out.push_str(opening::bool_key(self.reopen_where_left));
        out.push('\n');
        out.push_str(
            // ui-text-exempt: file comments, never displayed in the UI.
            "\n\
             # The rendering standard you picked in Settings, if you picked one.\n\
             # Blank means none. This records WHAT YOU ASKED FOR; the settings\n\
             # it implies are written above and are what actually renders. Most\n\
             # of the PDF/X and PDF/A standards ask a renderer for exactly the\n\
             # same thing, so this is the only place your particular choice is\n\
             # kept.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("chosen_standard = ");
        out.push_str(self.chosen_standard.as_deref().unwrap_or(""));
        out.push('\n');
    }

    pub(super) fn write_part_3(&self, out: &mut String) {
        out.push_str(
            "\n\
             # Your name, written into every comment you author (the PDF calls\n\
             # it the annotation's title). Blank leaves comments anonymous,\n\
             # which is legal and is what pdfcer did before this existed.\n\
             # It goes into files you send to other people, so it is yours to\n\
             # set rather than something pdfcer guesses from your Windows login.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("author_name = ");
        out.push_str(&self.author_name);
        out.push('\n');
        out.push_str(
            "\n\
             # Where Acrobat is — OPERATOR_REQUESTS.md O122. Leave this blank\n\
             # and pdfcer asks Windows itself, preferring Acrobat Pro over\n\
             # Acrobat Reader. Fill it in with the full path to the program to\n\
             # point at a particular installation: a portable copy, a second\n\
             # version, or one Windows has not been told about. If nothing is\n\
             # found and nothing is set here, the Acrobat button beside\n\
             # Read / Review / Edit is simply not shown.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("acrobat_path = ");
        out.push_str(&self.acrobat_path);
        out.push('\n');
        out.push_str(
            "\n\
             # Where Acrobat's downloaded trust list is — the AATL + EU Trusted\n\
             # Lists file Acrobat writes as addressbook.acrodata. Leave this\n\
             # blank and pdfcer looks in the usual per-user locations. Fill it\n\
             # in to point at a particular store. This is only a LOCATION:\n\
             # whether pdfcer may read it at all is acrobat_trust_store in\n\
             # settings.txt, which is off until you turn it on.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("acrobat_trust_store_path = ");
        out.push_str(&self.acrobat_trust_store_path);
        out.push('\n');
        out.push_str(
            "\n\
             # ---------------------------------------------------------------\n\
             # What you see when a document first opens. Both of these apply to\n\
             # the NEXT document opened, not to the one already on screen.\n\
             # ---------------------------------------------------------------\n\
             \n\
             # How the first page is sized: page | width | height | actual\n\
             # page   = the whole page fits the window. The shipped answer.\n\
             # width  = the full width fits; the bottom may run off screen.\n\
             # height = the full height fits; the side may run off screen.\n\
             # actual = one page point per screen point, whatever that shows.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("opening_fit = ");
        out.push_str(self.opening_fit.key());
        out.push('\n');
        out.push_str(
            // ui-text-exempt: file comments, never displayed in the UI.
            "\n\
             # What the mouse wheel does on a single page: scroll | flip\n\
             # scroll = move within the sheet. The shipped answer.\n\
             # flip   = turn to the next or previous page.\n\
             # Ignored under a continuous display mode, where the wheel\n\
             # scrolls the whole document by definition.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("paste_chords = ");
        out.push_str(self.paste_chords.key());
        out.push('\n');
    }

    pub(super) fn write_part_4(&self, out: &mut String) {
        // ui-text-exempt: settings-file COMMENT text. Read in a text editor,
        // never rendered by this program.
        out.push_str(
            "# shade_form_fields: wash the fillable fields so you can see what\n\
             # accepts typing, the way Acrobat does. On screen only - it never\n\
             # reaches a print, an export or a saved file. true or false.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("shade_form_fields = ");
        out.push_str(if self.shade_form_fields {
            "true"
        } else {
            "false"
        });
        out.push('\n');
        // ui-text-exempt: settings-file COMMENT text, as above.
        out.push_str(
            "\n\
             # ocr_layer_colour: what colour the recognised text is drawn in\n\
             # when you turn the text layer on over a scan. Hex, as #RRGGBB.\n\
             # On screen only - the recognised text is invisible in the file\n\
             # itself and this never reaches a print, an export or a save.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("ocr_layer_colour = ");
        out.push_str(&ocrlayer::format(self.ocr_layer_colour));
        out.push('\n');
        // ui-text-exempt: settings-file COMMENT text, as above.
        out.push_str(
            "\n\
             # deskew_min_confidence: File > Straighten scans turns a page only\n\
             # when its tilt was measured at least this sure, in percent\n\
             # (0-100). 0 turns every page whose tilt could be measured.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("deskew_min_confidence = ");
        out.push_str(&self.deskew_min_confidence.to_string());
        out.push('\n');
        // ui-text-exempt: a file KEY, as above.
        out.push_str("wheel_paging = ");
        out.push_str(self.wheel_paging.key());
        out.push('\n');
        // ui-text-exempt: settings-file COMMENT text, as above.
        out.push_str(
            "\n\
             # remote_control: ask | always | never. Whether another program\n\
             # you run (an AI assistant, a script) may drive this window.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("remote_control = ");
        out.push_str(self.remote_control.key());
        out.push('\n');
        // O80. Written only when he has stated one — an absent key is how
        // "fall through to the per-mode default" is spelled on disk, and
        // emitting a value for `None` would make the file claim a preference
        // nobody expressed. The comment goes above it either way, so somebody
        // reading the file finds out the setting exists even when it is unset.
        out.push_str(
            "\n\
             # default_page_display: how a document this program has never\n\
             # opened is laid out. Values:\n\
             #   single | continuous | facing | facing_continuous\n\
             # A document you HAVE opened remembers its own arrangement and\n\
             # ignores this. Leave the line out entirely to let each mode\n\
             # choose -- Read opens continuous, everything else single page.\n",
        );
    }

    pub(super) fn write_part_5(&self, out: &mut String) {
        if let Some(engine) = self.ocr_engine {
            // ui-text-exempt: settings-file COMMENT text, as above.
            out.push_str(
                "\n\
                 # ocr_engine: the recogniser Recognise text uses - ocrs or ocrcer.\n\
                 # Remembered from the last run; chosen in that window.\n",
            );
            // ui-text-exempt: a file KEY, as above.
            out.push_str("ocr_engine = ");
            out.push_str(engine.key());
            out.push('\n');
        }
        if let Some(server) = &self.sign_timestamp_server {
            // ui-text-exempt: settings-file COMMENT text and a file KEY, as above.
            out.push_str(
                "\n\
                 # sign_timestamp_server: the RFC 3161 server Sign last asked.\n\
                 # Remembered from the last signature; delete the line for none.\n\
                 sign_timestamp_server = ",
            );
            out.push_str(server);
            out.push('\n');
        }
        if let Some(display) = self.default_page_display {
            // ui-text-exempt: a file KEY, as above.
            out.push_str("default_page_display = ");
            out.push_str(display.id());
            out.push('\n');
        }
        out.push_str(
            "\n\
             # smart_select: true | false. With this on, clicking a drawing\n\
             # that was placed as one piece -- a title block, a stamped\n\
             # detail -- selects the whole piece, and double-clicking goes\n\
             # inside it. With it off a click selects the individual line\n\
             # under the pointer, which is how pdfcer behaved before\n\
             # 2026-08-31.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("smart_select = ");
        out.push_str(opening::bool_key(self.smart_select));
        out.push('\n');
        out.push_str(
            "\n\
             # text_chunks: true | false. With this on, selecting a block\n\
             # of text draws a thin box round each chunk inside it, so\n\
             # the piece a further click would pick up can be seen before\n\
             # the click. It changes nothing about what is selected or\n\
             # about what is saved.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("text_chunks = ");
        out.push_str(opening::bool_key(self.text_chunks));
        out.push('\n');
        out.push_str(
            "\n\
             # open_paragraphs: true | false. With this on, a click in a\n\
             # line of a paragraph opens the whole paragraph, and it\n\
             # re-wraps as you edit it. Off, a click opens one line.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("open_paragraphs = ");
        out.push_str(opening::bool_key(self.open_paragraphs));
        out.push('\n');
    }

    pub(super) fn write_part_6(&self, out: &mut String) {
        out.push_str(
            "\n\
             # find_zoom_on_jump: true | false. With this on, going to a\n\
             # search hit centres the hit on the canvas, and re-applies Fit\n\
             # page or Fit width to whatever page the hit is on -- so on a\n\
             # set whose sheets are different sizes, the zoom changes as you\n\
             # step through the results. With it off the page still changes\n\
             # and the hit is still highlighted, but the page is left where\n\
             # it is on the canvas at the size you were reading at, and the\n\
             # zoom readout shows a percentage instead of a fit. The checkbox\n\
             # is in the find bar's Options menu, named Zoom.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("find_zoom_on_jump = ");
        out.push_str(opening::bool_key(self.find_zoom_on_jump));
        out.push('\n');
        out.push_str(
            "\n\
             # find_trim_query: true | false. With this on, spaces, tabs\n\
             # and other blank characters at the START or the END of what\n\
             # you type in the find bar are ignored, so text copied out of\n\
             # a spreadsheet still finds the same words on the page. Blanks\n\
             # in the MIDDLE of the query are always kept. With it off the\n\
             # query is searched for exactly as typed. Either way the find\n\
             # bar says so when what you typed has a blank at an end. The\n\
             # tick is in Settings, under Copying and extracting text.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("find_trim_query = ");
        out.push_str(opening::bool_key(self.find_trim_query));
        out.push('\n');
        out.push_str(
            "\n\
             # ask_default_app: true | false. With this on, pdfcer offers\n\
             # once, on startup, to add itself to the list of programs\n\
             # Windows uses for PDF files. Ticking Do not ask me again in\n\
             # that offer sets this to false. It only governs the\n\
             # QUESTION -- the button that does it stays at the top of\n\
             # Settings either way, so nothing is lost by turning the\n\
             # offer off. Note that no program can make itself the\n\
             # default PDF viewer on Windows 10 or 11: pdfcer can only\n\
             # put itself in the list, and Windows then asks you to\n\
             # confirm.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("ask_default_app = ");
        out.push_str(opening::bool_key(self.ask_default_app));
        out.push('\n');
        out.push_str(
            "\n\
             # page_previews: true | false. Whether the Pages panel draws a\n\
             # small picture of each sheet. Turning it off leaves the page\n\
             # numbers and every page command working; only the pictures go.\n\
             #\n\
             # page_preview_budget_ms: how long pdfcer may spend drawing ONE\n\
             # of those pictures, in milliseconds. A page that runs over is\n\
             # skipped on its own and the rest of the document still draws.\n\
             # Raising the number draws the skipped ones again.\n\
             #\n\
             # SET IT TO 0 FOR NO LIMIT -- pdfcer will then finish every\n\
             # page however long it takes, and the window does not respond\n\
             # while it does. Anything else is held between 100 and 60000.\n",
        );
        // ui-text-exempt: file KEYS, as above.
        out.push_str("page_previews = ");
        out.push_str(opening::bool_key(self.page_previews));
        out.push('\n');
        out.push_str("page_preview_budget_ms = "); // ui-text-exempt: a file KEY, as above.
        out.push_str(&self.page_preview_budget_ms.to_string());
        out.push('\n');
    }

    pub(super) fn write_part_7(&self, out: &mut String) {
        out.push_str(
            "\n\
             # ribbon_auto_hide / rail_auto_hide: true | false. With one of\n\
             # these on, that strip stays out of the way until you move the\n\
             # pointer onto it, and then it appears OVER the drawing rather\n\
             # than pushing it down or sideways -- so nothing you were about\n\
             # to click moves. The ribbon keeps its row of tab names either\n\
             # way, and the rail keeps a narrow marked edge, so there is\n\
             # always somewhere to put the pointer to get the strip back.\n",
        );
        // ui-text-exempt: file KEYS, as above.
        out.push_str("ribbon_auto_hide = ");
        out.push_str(opening::bool_key(self.ribbon_auto_hide));
        out.push('\n');
        out.push_str("rail_auto_hide = "); // ui-text-exempt: a file KEY, as above.
        out.push_str(opening::bool_key(self.rail_auto_hide));
        out.push('\n');
        // ui-text-exempt: settings-file COMMENT text and KEYS.
        out.push_str("\n# ribbon_tabs_show / dock_tabs_show: both | glyph | text\n");
        out.push_str("ribbon_tabs_show = "); // ui-text-exempt: a file KEY.
        out.push_str(crate::tabface::key(self.ribbon_tab_face));
        out.push_str("\ndock_tabs_show = "); // ui-text-exempt: a file KEY.
        out.push_str(crate::tabface::key(self.dock_tab_face));
        out.push('\n');
        out.push_str(
            "\n\
             # Which overlays are already switched on: true | false.\n\
             # Rulers take a strip off the top and left of the drawing area.\n\
             # Guides are dragged OUT OF a ruler, so placing one needs both\n\
             # show_guides and show_rulers on.\n",
        );
        // ui-text-exempt: a file KEY, as above. Three keys, written together
        // under one comment block because they are one setting in the window
        // and a reader meeting them apart would not know they interlock.
        for (key, value) in [
            ("show_rulers", self.chrome.rulers),
            ("show_grid", self.chrome.grid),
            ("show_guides", self.chrome.guides),
        ] {
            out.push_str(key);
            // ui-text-exempt: the file format's own `key = value` separator,
            // never displayed. The three single-key writes above spell it into
            // their key literal; a loop cannot, so it is its own push.
            out.push_str(" = ");
            out.push_str(opening::bool_key(value));
            out.push('\n');
        }
    }

    pub(super) fn write_part_8(&self, out: &mut String) {
        // The print group's whole block — see `printing::write_block`, which
        // sits beside the parser that reads it back.
        printing::write_block(&self.print, out);

        // Off-page display, one answer per ribbon mode. Same arrangement and
        // same reason: `offpage::write_block` sits beside the parser that
        // reads it back. Its comment block is written even when the operator
        // has answered nothing, because a preference nobody can discover is a
        // preference nobody has.
        offpage::write_block(&self.off_page, out);

        // The three Export windows' groups -- O196. Same arrangement, same
        // reason, and written unconditionally for the same one: the comment
        // blocks are how an operator learns that `export_image_format` exists
        // and what may be written there.
        exporting::write_block(&self.export, out);
        shortcuts::write_block(&self.shortcuts, out);
        snapshot::write_block(&self.snapshot, out);
        ocrmodels::write_block(&self.ocr_models, out);
        trust::write_block(&self.trust, out);
        pictures::write_block(&self.pictures, out);
        super::card::write_block(&self.card, out);
        formstyle::write_block(&self.form_style, out);
        markuptools::write_block(&self.markup_tools, out);
        overprint::write_block(self.overprint_default, out);
        super::pagelabels::write_block(self.page_labels, out);
        walkeye::write_block(self.walk_eye_mm, out);
        modelstart::write_block(self.model_start_walk, out);
        modelview::write_block(&self.model_view, out);
        settingstext::write_block(self.settings_text_scale, out);
        printpresets::write_block(&self.print_presets, out);
        self.flick_glide.write_block(out);
    }
}
