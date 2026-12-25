// NONOS Operating System (AGPL-3.0-or-later)
//! What `help` prints and how its rows are laid out, and who signed this terminal.

#[path = "../../capsule_terminal/src/command/builtin/help_layout.rs"]
pub mod help_layout;
#[path = "../../capsule_terminal/src/command/builtin/help_lines.rs"]
pub mod help_lines;
#[path = "../../capsule_terminal/src/command/builtin/help_pages.rs"]
pub mod help_pages;
// How `help <cmd>` breaks its sentence to fit the screen.
#[path = "../../capsule_terminal/src/term/util/wrap_words.rs"]
pub mod wrap_words;
// The key sets of the hint bar, held to the keys page so the two never disagree.
// footer.rs mounts them, as the capsule does; this is the same module.
pub use crate::footer::hint_sets;
#[path = "../../capsule_terminal/src/command/builtin/tool_list.rs"]
pub mod tool_list;

/// The entry of this terminal in the attestation registry, as `whoami`, `version`
/// and the splash say who signed it.
#[path = "../../capsule_terminal/src/command/builtin/receipt/own.rs"]
pub mod receipt_own;

#[cfg(test)]
pub(super) mod help_rows;

#[cfg(test)]
#[path = "help/help_narrow_tests.rs"]
mod help_narrow_tests;
#[cfg(test)]
mod help_tests;
#[cfg(test)]
mod help_truth_tests;
#[cfg(test)]
mod hint_tests;
#[cfg(test)]
mod tool_tests;
