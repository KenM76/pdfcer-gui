//! # `pdfcer-gui-chrome` — the shell's chrome as values
//!
//! The ribbon's tabs and the command lists the manifest checks against, the
//! dock layout's file, and pdfcer's own canvas cursors. `pdfcer-gui`
//! assembles the manifest from [`ribbontabs`] and [`commandregisters`].

#![forbid(unsafe_code)]

/// pdfcer's own crosshair and I-beam cursors, supplied to the OS.
pub mod cursor;

/// Where and when the dock layout is written to disk.
pub mod dockpersist;

/// The planned, directed and tab-scoped command lists the manifest checks against.
pub mod commandregisters;

/// Nine of the ribbon's tabs, as `egui_shell` values.
pub mod ribbontabs;

/// Drawing the left rail.
pub mod rail;

/// What is in the left rail.
pub mod railmanifest;

/// The documents this operator had open, on disk.
pub mod recentfiles;

/// Attaching the context menus to the command registry.
pub mod menus_wiring;

/// Binding the menus, the registry and a frame's conditions for a right-click site.
pub mod menuhost;

/// The chrome's own wording.
pub mod text;

/// Which ribbon groups give up their rows first.
pub mod ribbonladder;

/// The keyboard-shortcuts reference window.
pub mod shortcutsdialog;

/// The reach allow-list.
pub mod reachregister;
