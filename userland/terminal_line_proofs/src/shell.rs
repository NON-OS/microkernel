// NONOS Operating System (AGPL-3.0-or-later)
//! How a typed line becomes words, statements and redirects, and "did you mean".

// The tokenizer, the `;`/`&&`/`&` split, and the redirect plan the dispatch
// and a tool job both read.
#[path = "../../nonos_shell/src/parse/mod.rs"]
pub mod parse;
#[path = "../../nonos_shell/src/redirect.rs"]
pub mod redirect;
#[path = "../../nonos_shell/src/statements.rs"]
pub mod statements;
// The start blob a load through the installer carries, as `nonos dev run`
// writes it (install_env_tests.rs).
#[path = "../../nonos_dev/src/start.rs"]
pub mod dev_start;
#[path = "../../nonos_shell/src/tool_admit.rs"]
pub mod tool_admit;

#[path = "../../nonos_shell/src/suggest.rs"]
pub mod suggest;

// What a name no command runs opens, and the log line it leaves.
#[path = "../../capsule_terminal/src/command/builtin/nox/open_name.rs"]
pub mod open_name;

#[cfg(test)]
mod glob_tests;
#[cfg(test)]
mod install_env_tests;
#[cfg(test)]
mod open_name_tests;
#[cfg(test)]
mod redirect_tests;
#[cfg(test)]
mod start_env_tests;
#[cfg(test)]
mod suggest_tests;
#[cfg(test)]
mod words_tests;
