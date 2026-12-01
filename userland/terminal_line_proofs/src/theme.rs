// NONOS Operating System (AGPL-3.0-or-later)
//! The four themes, so every colour text is drawn in is held to its contrast,
//! System's worked out from the OS theme, the choice list over them, the
//! ground a search match takes in each, and the picker that tries them on the
//! window.

#[path = "../../capsule_terminal/src/term/theme/choice.rs"]
pub mod choice;
#[path = "../../capsule_terminal/src/term/theme/found.rs"]
pub mod found;
#[path = "../../capsule_terminal/src/term/theme/system.rs"]
pub mod system;

#[path = "../../capsule_terminal/src/term/theme/profiles.rs"]
pub mod profiles;
#[path = "../../capsule_terminal/src/term/theme/types.rs"]
pub mod types;
#[path = "../../capsule_terminal/src/term/theme_pick.rs"]
pub mod theme_pick;
/// The base colours a palette takes, where the capsule names them.
pub use crate::ansi;

#[cfg(test)]
#[path = "theme_pick_tests.rs"]
mod theme_pick_tests;
