//! What a shape takes from the `<svg>` and `<g>` elements around it: their
//! paint attributes, and whether it is part of the drawing's marked accent.

use super::{IconError, attr};

/// The paint attributes a container passes down.
const INHERITED: [&str; 6] = [
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-dasharray",
    "fill",
];

/// One open container.
struct Open {
    /// Its paint attributes followed by those of the containers around it.
    paint: String,
    accent: bool,
}

/// The containers open at the current point of the document.
#[derive(Default)]
pub(super) struct Containers(Vec<Open>);

impl Containers {
    /// Enter a container, given its tag body. A container that moves its
    /// children is refused: ignoring it would draw them in the wrong place.
    pub(super) fn open(&mut self, name: &str, body: &str) -> Result<(), IconError> {
        if attr(body, "transform").is_some() {
            return Err(IconError::UnsupportedElement(name.to_owned()));
        }
        if body.ends_with('/') {
            return Ok(());
        }
        let paint = self.painted(&inheritable(body));
        let accent = self.in_accent() || attr(body, "id") == Some("accent");
        self.0.push(Open { paint, accent });
        Ok(())
    }

    /// Leave the innermost container.
    pub(super) fn close(&mut self) {
        self.0.pop();
    }

    /// `body` followed by the attributes it inherits; [`attr`] reads the first
    /// of a name, so a shape's own attribute wins.
    pub(super) fn painted(&self, body: &str) -> String {
        match self.0.last() {
            // ui-text-exempt: SVG attribute text, parsed and never shown
            Some(around) => format!("{body} {}", around.paint),
            None => body.to_owned(),
        }
    }

    /// Whether a shape here belongs to a `<g id="accent">`.
    pub(super) fn in_accent(&self) -> bool {
        self.0.last().is_some_and(|open| open.accent)
    }
}

/// The inherited attributes of one tag body, as attribute text.
fn inheritable(body: &str) -> String {
    INHERITED
        .iter()
        .filter_map(|name| attr(body, name).map(|value| format!("{name}=\"{value}\"")))
        .collect::<Vec<_>>()
        .join(" ") // ui-text-exempt: SVG attribute text, never shown
}
