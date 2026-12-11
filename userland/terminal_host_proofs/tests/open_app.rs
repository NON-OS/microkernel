// NONOS Operating System (AGPL-3.0-or-later)
//! Exercise the Terminal launch command against the desktop app list.
extern crate alloc;
extern crate self as nonos_libc;

#[path = "open_app/services.rs"]
mod services;
pub use services::{ipc_send_to_pid, slice, term, world};
#[path = "../../capsule_terminal/src/command/builtin/nox/unknown_open.rs"]
mod launch;
mod unknown {
    pub use crate::launch::open as launch_named;
}
#[path = "../../capsule_terminal/src/command/builtin/nox/run.rs"]
mod run;

use term::state::State;

#[test]
fn the_command_opens_the_wallet_by_its_desktop_label() {
    let mut state = State::default();
    assert!(run::run(&mut state, &[b"wallet"]));
    assert_eq!(state.scrollback.line, b"Wallet is opening");
}

#[test]
fn the_wallet_refusal_reaches_the_console() {
    let mut state = State::default();
    services::refuse(true);
    let ok = run::run(&mut state, &[b"wallet"]);
    services::refuse(false);
    assert!(!ok);
    assert_eq!(state.scrollback.line, b"Wallet is turned off in setup");
}

#[test]
fn the_terminal_alias_still_focuses_the_service() {
    let mut state = State::default();
    assert!(run::run(&mut state, &[b"term"]));
    assert_eq!(state.scrollback.line, b"launched");
}
