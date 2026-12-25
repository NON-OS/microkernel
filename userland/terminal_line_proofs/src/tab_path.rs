// NONOS Operating System (AGPL-3.0-or-later)
//! Tab completion of file names, on the capsule's own helper and the
//! working-folder resolution it is given.

#[path = "../../capsule_terminal/src/event/complete_path.rs"]
pub mod complete_path;
#[path = "../../capsule_terminal/src/term/cwd/resolve.rs"]
pub mod resolve;

#[cfg(test)]
#[path = "tab_path/tests.rs"]
mod tests;
