// NONOS Operating System (AGPL-3.0-or-later)
//! The palette mounts: the entries a query keeps, the shared menu that draws
//! them, the pointer over it, the painter and the state, by the names the
//! capsule sources give each other.

#[path = "../../capsule_terminal/src/palette/entry.rs"]
pub mod entry;
#[path = "../../capsule_terminal/src/palette/filter.rs"]
pub mod filter;
#[path = "../../capsule_terminal/src/palette/geom.rs"]
pub mod geom;
#[path = "../../capsule_terminal/src/paint/palette.rs"]
pub mod palette_paint;
#[path = "../../capsule_terminal/src/paint/palette_ptr.rs"]
pub mod palette_ptr;
#[path = "../../capsule_terminal/src/paint/palette_view.rs"]
pub mod palette_view;
#[path = "../../capsule_terminal/src/palette/state.rs"]
pub mod state;
#[path = "../../capsule_terminal/src/palette/state_edit.rs"]
pub mod state_edit;
#[path = "../../capsule_terminal/src/palette/verbs.rs"]
pub mod verbs;
