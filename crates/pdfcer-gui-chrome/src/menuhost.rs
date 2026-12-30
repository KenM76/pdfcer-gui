//! The one seam between a right-click site and the menu engine: binds the menu
//! document, the command registry and one frame's conditions.

use egui_shell::manifest::Shell;
use egui_shell::menu::{Menu, Menus};
use egui_shell::{CommandRegistry, ConditionSet, HandlerToken};

/// **The one seam between a right-click site and the menu engine.**
#[derive(Clone, Copy)]
pub struct MenuHost<'a> {
    /// The document the menus live in. `Shell` implements
    /// `egui_shell::menu::MenuLookup`, and it is also what supplies the
    /// chord hints: a menu row shows the chord **the keymap binds**, so an
    /// operator who rebinds a key sees the menu follow with nothing else to
    /// keep in step.
    shell: &'a Shell,
    /// Every command this build has.
    registry: &'a CommandRegistry,
    /// The conditions the frame was composed with.
    ///
    /// A *snapshot*, taken before any widget was drawn — which is why
    /// [`Self::with_condition`] exists. See its docs; the staleness it
    /// repairs is not hypothetical.
    conditions: &'a ConditionSet,
}

impl<'a> MenuHost<'a> {
    /// Bind the menu document, the registry and this frame's conditions
    /// together.
    #[must_use]
    pub fn new(
        shell: &'a Shell,
        registry: &'a CommandRegistry,
        conditions: &'a ConditionSet,
    ) -> Self {
        Self {
            shell,
            registry,
            conditions,
        }
    }

    /// **The operator-visible label of `id`, from the one registry the ribbon
    /// reads.**
    #[must_use]
    pub fn label(&self, id: &str) -> Option<&str> {
        self.registry.get(id).map(|c| c.label.as_str())
    }

    /// **The chord bound to `id` by the operator's own keymap**, if any.
    #[must_use]
    pub fn chord(&self, id: &str) -> Option<String> {
        egui_shell::menu::shortcut::Shortcuts::of(self.shell)
            .get(id)
            .map(str::to_owned)
    }

    /// The conditions this host evaluates predicates against.
    #[must_use]
    pub fn conditions(&self) -> &ConditionSet {
        self.conditions
    }

    /// **This frame's conditions, with one condition corrected.**
    #[must_use]
    pub fn with_condition(&self, condition: &str, holds: bool) -> ConditionSet {
        self.with_conditions(&[(condition, holds)])
    }

    /// The same correction, for **several** conditions at once.
    #[must_use]
    pub fn with_conditions(&self, pairs: &[(&str, bool)]) -> ConditionSet {
        let mut set = self.conditions.clone();
        for &(condition, holds) in pairs {
            if holds {
                set.set(condition);
            } else {
                set.clear(condition);
            }
        }
        set
    }

    /// Attach the menu for `context_id` to a widget's secondary click, and
    /// report the commands the operator chose.
    #[must_use]
    pub fn attach(&self, response: &egui::Response, context_id: &str) -> Vec<HandlerToken> {
        self.attach_with(response, context_id, self.conditions)
    }

    /// [`Self::attach_with`], with `custom` drawing the menu's custom rows.
    #[must_use]
    pub fn attach_custom(
        &self,
        response: &egui::Response,
        context_id: &str,
        conditions: &ConditionSet,
        custom: &mut dyn FnMut(&mut egui::Ui, &str) -> Option<HandlerToken>,
    ) -> Vec<HandlerToken> {
        crate::menus_wiring::attach_custom(
            self.shell,
            self.registry,
            response,
            context_id,
            conditions,
            custom,
        )
    }

    /// [`Self::attach`], against conditions the caller has corrected.
    ///
    /// The companion to [`Self::with_condition`]; see its docs for the
    /// frame-ordering hazard both exist for.
    #[must_use]
    pub fn attach_with(
        &self,
        response: &egui::Response,
        context_id: &str,
        conditions: &ConditionSet,
    ) -> Vec<HandlerToken> {
        // The two optional capabilities every pdfcer context menu is
        // built with — the rect sink that makes a row clickable by a driven
        // check, and the icon painter that makes a row draw the glyph its
        // command already names — live in [`super::menus_wiring`], with the
        // full account of why each exists and what its absence cost.
        //
        // They are there rather than here because both are properties of
        // the BUILD, identical on every frame and at every call site, while
        // this type exists to bind one frame's document, registry and
        // conditions. Mixing the two put the answer to "why does a menu row
        // have a glyph?" in the middle of a lifetime-juggling struct.
        crate::menus_wiring::attach(self.shell, self.registry, response, context_id, conditions)
    }

    /// **Whether right-clicking this context would produce a menu at all.**
    #[must_use]
    pub fn would_open(&self, context_id: &str) -> bool {
        self.would_open_with(context_id, self.conditions)
    }

    /// [`Self::would_open`], against conditions the caller has corrected.
    #[must_use]
    pub fn would_open_with(&self, context_id: &str, conditions: &ConditionSet) -> bool {
        Menu::would_open(self.shell, self.registry, context_id, conditions)
    }
}

impl std::fmt::Debug for MenuHost<'_> {
    /// Deliberately shallow. A `Shell` and a `CommandRegistry` printed in
    /// full are thousands of lines, and a `MenuHost` appears in a trace to
    /// answer "was one supplied at all", never "what is in it".
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuHost")
            .field("menus", &self.shell.menus.as_ref().map_or(0, Menus::len))
            .field("commands", &self.registry.len())
            .field("conditions", &self.conditions.iter().count())
            .finish()
    }
}
