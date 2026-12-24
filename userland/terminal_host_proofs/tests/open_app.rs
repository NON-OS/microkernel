// NONOS Operating System (AGPL-3.0-or-later)
//! Exercise the Terminal launch command against the desktop app list.
extern crate alloc;
extern crate self as nonos_app_skeleton;
extern crate self as nonos_libc;

#[path = "open_app/services.rs"]
mod services;
pub use services::{ipc_send_to_pid, slice, term, world};
#[path = "../../capsule_terminal/src/command/builtin/nox/unknown_open.rs"]
mod launch;
#[path = "../../app_skeleton/src/log_line.rs"]
pub mod log_line;
#[path = "../../capsule_terminal/src/command/builtin/nox/open_name.rs"]
mod open_name;
mod unknown {
    pub use crate::launch::open as launch_named;
}
#[path = "../../capsule_terminal/src/command/builtin/nox/run.rs"]
mod run;

use slice::bytes::last_said;
use term::state::State;

#[test]
fn the_command_opens_the_wallet_by_its_desktop_label() {
    let mut state = State::default();
    assert!(run::run(&mut state, &[b"wallet"]));
    assert_eq!(state.scrollback.line, b"Wallet is opening");
    assert_eq!(last_said().unwrap(), b"[TERM-OPEN] Wallet opened: Wallet is opening\n");
}

#[test]
fn the_wallet_refusal_reaches_the_console() {
    let mut state = State::default();
    services::refuse(true);
    let ok = run::run(&mut state, &[b"wallet"]);
    services::refuse(false);
    assert!(!ok);
    assert_eq!(state.scrollback.line, b"Wallet is turned off in setup");
    let said = last_said().unwrap();
    assert_eq!(said, b"[TERM-OPEN] Wallet not opened: Wallet is turned off in setup\n");
}

#[test]
fn the_terminal_alias_still_focuses_the_service() {
    let mut state = State::default();
    assert!(run::run(&mut state, &[b"term"]));
    assert_eq!(state.scrollback.line, b"launched");
}

#[test]
fn tide_is_named_as_missing_from_this_image_however_it_is_typed() {
    for typed in [&b"tide"[..], b"Tide", b"T-i_de"] {
        let said = open_name::elsewhere(typed).expect("tide is named");
        assert!(said.starts_with(b"tide: not on this image"), "{typed:?}");
    }
    assert_eq!(open_name::elsewhere(b"wallet"), None, "an app this image has is not");
}
