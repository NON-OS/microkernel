// NONOS Operating System (AGPL-3.0-or-later)
//! What `ps` prints: each process by its name, what it is doing in plain
//! words and its memory in MB, laid out for the width of the Terminal.

#[path = "../../capsule_terminal/src/command/builtin/ps_rows.rs"]
pub mod ps_rows;

#[cfg(test)]
mod ps_tests;
