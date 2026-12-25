//! Pre-placed empty signature fields: where the author left a box to sign in.

use pdfcer_core::edit::EditSession;
use pdfcer_model::page_tree::Page;

/// **One pre-placed, empty signature field — a box the document's author put
/// there for somebody to sign in.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SigField {
    /// The fully qualified field name (`/T`, dotted through its ancestors).
    /// This is what `SignRequest::field_name` takes.
    pub name: String,
    /// The 0-based page the widget sits on, when it could be resolved.
    ///
    /// `None` rather than a guess. `/P` is optional on a widget (§12.5.2), and
    /// a field whose widget is in no page's `/Annots` either has no page or has
    /// one this shell could not find; saying *"page 1"* in either case would be
    /// a sentence about the document that the document does not support.
    pub page: Option<usize>,
    /// Whether the field's own rectangle has no area — the author's own choice
    /// of an **invisible** signature (§12.7.4.5), honoured rather than
    /// corrected.
    pub invisible: bool,
    /// **The field carries a `/Lock` (Table 233): signing it FREEZES fields the
    /// author nominated.**
    ///
    /// The engine honours it as a `/FieldMDP` signature reference (§12.8.2.4),
    /// copying Action and Fields from the lock. `Some` carries the lock's own
    /// `/Action` name — `All`, `Include`, `Exclude` — so the sentence beside the
    /// field can say *which* freeze it is.
    ///
    /// Disclosed **before** the press, not in the summary afterwards. The
    /// engine reports it on `SignReport::field_lock` and this shell shows that
    /// too, but a consequence an operator learns about after the file is written
    /// is a consequence he did not consent to.
    pub locks: Option<String>,
    /// Whether the field carries an `/SV` seed-value dictionary (Table 234) —
    /// conditions the author attached to signing it.
    pub constrained: bool,
    /// Why this field cannot be signed into, when it cannot.
    ///
    /// `None` means it can. Listed **with the reason** rather than filtered out,
    /// on this project's standing rule: an operator looking for the box the
    /// sender told him about needs to find it and be told why it is not
    /// offered — an absent row is indistinguishable from a document that never
    /// had one.
    pub unusable: Option<FieldBar>,
}

/// Why a pre-placed signature field cannot be signed into.
///
/// A closed set with one sentence each in [`crate::text::sign`], each mirroring
/// a `SignApplyError` the engine would raise if it were chosen anyway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldBar {
    /// The field's widgets are under `/Kids` rather than merged into the field
    /// dictionary. `SignApplyError::FieldHasKids` — the first cut signs into a
    /// merged field-widget only.
    HasKids,
}

impl SigField {
    /// Whether this field may be chosen.
    #[must_use]
    pub const fn selectable(&self) -> bool {
        self.unusable.is_none()
    }
}

/// **Read every empty `/FT /Sig` field out of the open document.**
#[must_use]
pub fn read_empty_signature_fields(session: &EditSession, pages: &[Page]) -> Vec<SigField> {
    use pdfcer_forms::forms::{FieldType, FieldValue};
    use pdfcer_model::graph::ObjectGraph;
    use pdfcer_model::object::Object;

    let graph = session.graph();
    let Some(form) = pdfcer_forms::forms::parse_acroform(&graph) else {
        return Vec::new();
    };
    form.fields
        .iter()
        .filter(|f| f.field_type == Some(FieldType::Signature))
        // `/V` present is a SIGNED field. `FieldValue::Signature` is the
        // projection's word for "a signature dictionary is this field's value";
        // anything else on a `/Sig` field is `Absent`.
        .filter(|f| f.value == FieldValue::Absent)
        .map(|f| {
            let dict = graph.resolved(f.id).as_dict();
            let locks = dict
                .and_then(|d| d.get(b"Lock"))
                .map(|o| graph.resolve(o))
                .and_then(Object::as_dict)
                .map(|lock| {
                    lock.get(b"Action")
                        .map(|o| graph.resolve(o))
                        .and_then(Object::as_name)
                        .map_or_else(
                            // ui-text-exempt: a PDF name from the operator's
                            // own file, echoed for the disclosure — not copy.
                            || String::from("All"),
                            |n| String::from_utf8_lossy(n.as_bytes()).into_owned(),
                        )
                });
            let constrained = dict.is_some_and(|d| d.contains_key(b"SV"));
            // `merged` is the projection's own answer to the same question
            // `/Kids` asks, and it is the one the engine's refusal keys on.
            let unusable = (!f.merged).then_some(FieldBar::HasKids);
            let widget = f.widgets.first();
            let invisible = widget.and_then(|w| w.rect).is_none_or(|r| {
                (r.urx - r.llx).abs() < f64::EPSILON || (r.ury - r.lly).abs() < f64::EPSILON
            });
            let page = widget
                .and_then(|w| w.page)
                .and_then(|id| pages.iter().position(|p| p.id == id));
            SigField {
                name: f.fully_qualified_name.clone(),
                page,
                invisible,
                locks,
                constrained,
                unusable,
            }
        })
        .collect()
}
