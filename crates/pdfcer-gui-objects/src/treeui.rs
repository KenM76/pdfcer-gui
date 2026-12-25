//! What the operator has opened and picked in the Objects tree.

/// What the operator has opened and picked in the Objects tree.
#[derive(Default)]
pub struct ObjectTreeUi {
    /// Which object rows are expanded, by paint-order index.
    pub objects_expanded: std::collections::BTreeSet<usize>,
    /// Which part rows are expanded, by `(object, part)`.
    pub(crate) parts_expanded: std::collections::BTreeSet<(usize, usize)>,
    /// Which layer headings are folded; `None` is the no-layer heading.
    pub(crate) layers_collapsed: std::collections::BTreeSet<Option<pdfcer_model::object::ObjId>>,
    /// One paint-order index, **retired**: nothing in production writes or
    /// reads it.
    ///
    /// **It is not a selection**, and the distinction is load-bearing enough
    /// to have its own name. A selection is document-scoped, multi-valued,
    /// survives a page change, drives the contextual Format tab, and is what
    /// an edit acts on. This is one `usize` naming a row, page-scoped and
    /// cleared by `PanelsState::sync` on any page or revision change.
    ///
    /// # A panel-local focus is DELETED, never grown
    ///
    /// The distinction is what stops a shell acquiring two selections.
    /// Properties reads `OpenDoc::selection`, the Objects panel's row
    /// highlight reads the same, and a row click raises `Action::SelectObject`
    /// rather than writing here. Growing this instead — making it a `Vec`,
    /// letting it survive a page change, letting an edit act on it — produces
    /// a second, weaker selection that the canvas and the panel have to keep
    /// in step, and the drift between them is invisible until an edit acts on
    /// the wrong object.
    ///
    /// # Why the field is still declared
    ///
    /// Because three tests in `app::files` and `app::lifecycle` use it to pin a
    /// property that is still real and still worth pinning: **closing or
    /// re-opening a document must forget the paint-order indices the panels
    /// hold**, because an index names a position in a document that is no
    /// longer open. Those tests reach for the one index-bearing field they can
    /// set from outside, and deleting it would delete the assertion with it.
    ///
    focus: Option<usize>,
    /// The row a Shift+click range runs from: the last row clicked without
    /// Shift. Not a selection — it names where a range starts, and resets with
    /// the rest of this state on a page or revision change.
    pub(crate) range_anchor: Option<usize>,
    /// What the tree last followed of the selection.
    pub(crate) followed: crate::follow::Followed,
}

impl ObjectTreeUi {
    /// The retired paint-order focus index. See the field for why it is still
    /// declared.
    #[must_use]
    pub fn focus(&self) -> Option<usize> {
        self.focus
    }

    /// Set the retired focus index, **toggling**: setting the index already
    /// there clears it, so a row click would be its own undo.
    pub fn set_focus(&mut self, index: usize) {
        self.focus = if self.focus == Some(index) {
            None
        } else {
            Some(index)
        };
    }

    /// Toggle an object row's expansion.
    pub fn toggle_object(&mut self, index: usize) {
        if !self.objects_expanded.remove(&index) {
            self.objects_expanded.insert(index);
        }
    }

    /// Fold or unfold a layer heading.
    pub(crate) fn toggle_layer(&mut self, group: Option<pdfcer_model::object::ObjId>) {
        if !self.layers_collapsed.remove(&group) {
            self.layers_collapsed.insert(group);
        }
    }

    /// Toggle a part row's expansion.
    pub(crate) fn toggle_part(&mut self, object: usize, part: usize) {
        if !self.parts_expanded.remove(&(object, part)) {
            self.parts_expanded.insert((object, part));
        }
    }
}
