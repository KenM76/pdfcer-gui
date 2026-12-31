//! # `text::xfapreview` — the words for a dynamic XFA form
//!
//! The open-time sentence a dynamic form earns, and the copy of the form
//! preview window `pdfcer_gui_formdialogs::dialogs::xfa_preview` draws for
//! `view.form_preview`.

/// The status-line sentence when a dynamic XFA form opens: the pages shown
/// are the file's stand-in, and the computed ones are open beside them.
#[must_use]
pub fn opened_dynamic() -> &'static str {
    "This is a dynamic form: the page shown is the file's stand-in for programs \
     without a form engine. The form's own pages are open in Form preview; Use these \
     pages there makes them the document's pages."
}

/// The window's title.
#[must_use]
pub fn title() -> &'static str {
    "Form preview"
}

/// The standing caveat above the pages.
#[must_use]
pub fn caveat() -> &'static str {
    "These are the form's own pages, drawn from its layout with the values its data \
     holds. Click a field to fill it in: Enter writes the value into the form, and Ctrl+Z takes it back."
}

/// Shown while the layout is computed.
#[must_use]
pub fn working() -> &'static str {
    "Laying out the form…"
}

/// The form could not be laid out or drawn.
#[must_use]
pub fn failed(why: &str) -> String {
    format!("The form could not be drawn: {why}")
}

/// The heading over one computed page.
#[must_use]
pub fn page_heading(number: usize, of: usize) -> String {
    format!("Page {number} of {of}")
}

/// The heading over what was left out or approximated.
#[must_use]
pub fn notes_heading() -> &'static str {
    "What this preview leaves out"
}

/// The Close button.
#[must_use]
pub fn close() -> &'static str {
    "Close"
}

/// Why Use these pages wrote nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormPagesRefusal {
    /// The document is not a dynamic form.
    NotDynamic,
    /// The file carries this many signatures, which new pages would orphan.
    Signed(usize),
    /// A certification forbids changing the pages.
    Certified,
    /// The form could not be read or laid out.
    NotLaidOut,
}

impl FormPagesRefusal {
    /// The sentence for this refusal.
    #[must_use]
    pub fn line(self) -> std::borrow::Cow<'static, str> {
        use std::borrow::Cow;
        match self {
            Self::NotDynamic => {
                Cow::Borrowed("This form's pages are already the document's: nothing was replaced.")
            }
            Self::Signed(n) => Cow::Owned(format!(
                "This form carries {n} signature(s), which replacing its pages would break: \
                 nothing was replaced."
            )),
            Self::Certified => Cow::Borrowed(
                "This form's certification forbids changing its pages: nothing was replaced.",
            ),
            Self::NotLaidOut => Cow::Borrowed(
                "The form could not be laid out, so its pages could not be used: nothing was \
                 replaced.",
            ),
        }
    }
}

/// Why a value given in Form preview was not written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormFillRefusal {
    /// The field's data reference, this `bind ref` text, names no data value
    /// and does not say where one would go.
    DataRefAbsent(String),
    /// Nothing at the field takes a data value, and none could be made.
    Unbound,
    /// The field keeps a value per page, and a part of the form outside the
    /// page background has the page's data name, this one.
    PageDataCollision(String),
}

impl FormFillRefusal {
    /// The sentence for this refusal.
    #[must_use]
    pub fn line(&self) -> String {
        match self {
            Self::DataRefAbsent(reference) => format!(
                "Not filled in: this field's data reference ({reference}) does not say where in \
                 the form's data its value goes, so pdfcer cannot add it. Nothing was changed."
            ),
            Self::Unbound => "Not filled in: this field keeps no value in the form's data, and \
                 pdfcer cannot add one. Nothing was changed."
                .to_owned(),
            Self::PageDataCollision(name) => format!(
                "Not filled in: this field keeps a value on each page under the name \"{name}\", \
                 and another part of the form already uses that name for its own data. \
                 Nothing was changed."
            ),
        }
    }
}

/// What a click on a preview field does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldClick {
    /// Opens it for typing.
    Type,
    /// Turns a check box on or off.
    Toggle,
    /// Chooses a radio button.
    Choose,
    /// Opens its list of choices.
    Pick,
    /// Opens a list that takes several choices.
    PickSeveral,
}

/// A field's hover in the preview: what a click does.
#[must_use]
pub fn fill_hover(name: Option<&str>, click: FieldClick) -> String {
    let what = match click {
        FieldClick::Type => "click to fill in",
        FieldClick::Toggle => "click to turn on or off",
        FieldClick::Choose => "click to choose",
        FieldClick::Pick => "click to pick from its list",
        FieldClick::PickSeveral => "click to pick from its list; Ctrl+click picks several",
    };
    match name {
        Some(n) => format!("{n}: {what}"),
        None => {
            let mut c = what.chars();
            c.next()
                .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
        }
    }
}

/// The status line after a value was written into the form's data.
#[must_use]
pub fn filled(name: Option<&str>, shared: usize, created: &[String]) -> String {
    let field = name.map_or_else(|| "the field".to_owned(), |n| n.to_owned());
    let shared = match shared {
        0 => String::new(),
        n => format!(" {n} other field(s) share its data and show it too."),
    };
    let created = if created.is_empty() {
        String::new()
    } else {
        format!(
            " The form's data had no place for it, so pdfcer added: {}.",
            created.join(", ")
        )
    };
    format!("Filled in {field}.{shared}{created} Press Ctrl+Z to undo.")
}
