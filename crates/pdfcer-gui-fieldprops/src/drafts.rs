//! The selected form field's drafts: what the operator has typed into its
//! name, radio group, properties, option list and box, each keyed on what it
//! was seeded from. Held by the application's panel state and handed to the
//! field sections here; a half-typed value is the operator's state, not the
//! document's.

/// The form-field drafts the Properties panel's field sections edit.
#[derive(Default)]
pub struct FieldDrafts {
    /// The form-field rename draft, and which field it is for. See
    /// [`Self::field_rename_mut`] for why the key is stored beside it.
    field_rename: String,
    /// The fully-qualified name [`Self::field_rename`] was seeded from.
    field_rename_key: Option<String>,
    /// The radio-group draft for the selected radio button, and the
    /// `field#widget` it was seeded for.
    radio_group: String,
    radio_group_key: Option<String>,
    /// The two TYPED properties of the selected form field — its tooltip and
    /// its maximum length — and the `(name, epoch)` they were read at.
    ///
    /// Only two, and the omission is the design: every other property in
    /// `pdfcer_gui_fieldprops::fieldedit` is a checkbox that reads `field.flags` straight
    /// from the session each frame, so a press the engine refuses leaves the
    /// box where it was. A draft-backed boolean would show the operator's
    /// intent while the document silently disagreed with it.
    ///
    /// Here rather than on `OpenDoc` by this struct's own rule: a half-typed
    /// tooltip is the operator's state, not the document's.
    field_props: crate::fieldedit::FieldPropsDraft,
    /// The selected choice field's **option list** as it is being typed,
    /// and the `(name, epoch)` it was read at.
    ///
    /// Separate from [`Self::field_props`] rather than a field inside it,
    /// because it is a list of rows rather than a handful of scalars and
    /// because `pdfcer_gui_fieldprops::choiceopts` destructures it into three disjoint
    /// borrows in one frame. Same stamp rule, different shape.
    choice_opts: crate::choiceopts::ChoiceOptsDraft,
    /// The selected WIDGET's four typed numbers and its caption, and the
    /// `(name, widget index, epoch)` they were read at.
    ///
    /// Separate from [`Self::field_props`] rather than a field inside it,
    /// because the two have different stamps: a field draft is keyed on the
    /// name and this one has to be keyed on the name **and the placement**. One
    /// field can be drawn in three places with three different boxes, and a
    /// merged struct would need both keys and one reset rule for two lifetimes.
    widget_props: crate::widgetedit::WidgetPropsDraft,
}

impl FieldDrafts {
    /// **The rename draft for the selected form field**, re-seeded whenever the
    /// selection moves.
    pub fn field_rename_mut(&mut self, for_field: &str) -> &mut String {
        if self.field_rename_key.as_deref() != Some(for_field) {
            self.field_rename_key = Some(for_field.to_owned());
            self.field_rename = for_field.rsplit('.').next().unwrap_or(for_field).to_owned();
        }
        &mut self.field_rename
    }

    /// **The radio-group draft for the selected radio button**, seeded with
    /// `group` and re-seeded whenever `key` (the `field#widget`) changes.
    pub fn radio_group_mut(&mut self, key: &str, group: &str) -> &mut String {
        if self.radio_group_key.as_deref() != Some(key) {
            self.radio_group_key = Some(key.to_owned());
            self.radio_group = group.to_owned();
        }
        &mut self.radio_group
    }

    /// The selected form field's typed-property draft.
    ///
    /// No re-seed argument, like `PanelsState::text_style_mut` and unlike
    /// [`Self::field_rename_mut`]: the draft owns its own `(name, epoch)` stamp
    /// and decides for itself when what it holds is stale, which is right here
    /// because the staleness condition includes the edit epoch and a caller
    /// would have to be handed that as well.
    pub fn field_props_mut(&mut self) -> &mut crate::fieldedit::FieldPropsDraft {
        &mut self.field_props
    }

    /// The selected choice field's option-list draft. See
    /// [`Self::field_props_mut`]; this one owns the same `(name, epoch)` stamp.
    pub fn choice_opts_mut(&mut self) -> &mut crate::choiceopts::ChoiceOptsDraft {
        &mut self.choice_opts
    }

    /// The selected widget's typed-property draft. See
    /// [`Self::field_props_mut`]; this one's stamp carries the placement too.
    pub fn widget_props_mut(&mut self) -> &mut crate::widgetedit::WidgetPropsDraft {
        &mut self.widget_props
    }
}
