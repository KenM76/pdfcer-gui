//! # `pdfcer-gui-chrome` — the shell's chrome as values
//!
//! The manifest and the ribbon tabs it assembles, the command lists it is
//! checked against, the dock layout's file, and pdfcer's own canvas cursors.
//! `pdfcer-gui` supplies the menus and calls [`manifest::built_in`].

#![forbid(unsafe_code)]

/// pdfcer's own crosshair and I-beam cursors, supplied to the OS.
pub mod cursor;

/// Where and when the dock layout is written to disk.
pub mod dockpersist;

/// The planned, directed and tab-scoped command lists the manifest checks against.
pub mod commandregisters;

/// The assembled ribbon, modes, toolbar and keymap.
pub mod manifest;

/// The ribbon's tabs, as `egui_shell` values.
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
