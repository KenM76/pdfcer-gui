//! # `text::region` — this crate's share of the `region` wording, over the shared catalog.

pub use pdfcer_gui_base::text::region::*;

/// The status sentence after Redact region.
#[must_use]
pub const fn marked_region() -> &'static str {
    "Region marked for redaction. Nothing has been removed yet \u{2014} press Apply \
     redactions when you have checked the marks."
}

/// The Redact outside window's title.
#[must_use]
pub const fn outside_title() -> &'static str {
    "Redact outside the region"
}

/// The window's warning, for `pages` pages.
#[must_use]
pub fn outside_warning(pages: usize) -> String {
    let pages = if pages == 1 {
        "1 page".to_owned()
    } else {
        format!("{pages} pages")
    };
    format!(
        "This permanently removes all text, images, vector graphics and annotations \
         OUTSIDE the selected area on {pages}. Only the selected area remains."
    )
}

/// When the removal happens.
#[must_use]
pub const fn outside_when() -> &'static str {
    "Mark adds the redaction marks now; the content goes when you apply redactions, \
     and Undo takes the marks back until then."
}

/// Pages left out because they are not the region page's size.
#[must_use]
pub fn outside_skipped(skipped: usize, page_index: usize) -> String {
    let page = page_index + 1;
    match skipped {
        0 => String::new(),
        1 => format!(
            "1 page is a different size from page {page}, so the region would not sit on \
             it in the same place. It is left alone."
        ),
        n => format!(
            "{n} pages are a different size from page {page}, so the region would not sit \
             on them in the same place. They are left alone."
        ),
    }
}

/// The scope names no page this region can be used on.
#[must_use]
pub const fn outside_no_pages() -> &'static str {
    "No page in this choice is the region page's size."
}

/// The window's commit button.
#[must_use]
pub const fn outside_mark() -> &'static str {
    "Mark outside"
}

/// The window's cancel button.
#[must_use]
pub const fn outside_cancel() -> &'static str {
    "Cancel"
}

/// The status sentence after Redact outside.
#[must_use]
pub fn marked_outside(marked: usize, nothing: usize, skipped: usize) -> String {
    let mut s = match marked {
        1 => "Marked everything outside the region on 1 page for redaction.".to_owned(),
        n => format!("Marked everything outside the region on {n} pages for redaction."),
    };
    if nothing > 0 {
        s.push_str(&format!(
            " {nothing} had nothing outside the region and got no mark."
        ));
    }
    if skipped > 0 {
        s.push_str(&format!(" {skipped} of another size were left alone."));
    }
    s.push_str(
        " Nothing has been removed yet \u{2014} press Apply redactions when you have checked.",
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_warning_names_the_page_count() {
        assert!(outside_warning(3).contains("on 3 pages"));
        assert!(outside_warning(1).contains("on 1 page."));
        assert!(outside_skipped(0, 0).is_empty());
        assert!(marked_outside(2, 1, 1).contains("1 had nothing"));
    }
}
