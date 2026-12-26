// NONOS Operating System (AGPL-3.0-or-later)
//! A short press of the power button, from the person's side: the key the
//! router hands the shell puts up the Power Off confirmation and nothing
//! more; only the router's own "Power Off" on it sends the request, once;
//! Cancel, an answer with nothing asked, or one from any other sender sends
//! nothing.

use crate::shell_system_keys::input_source_rule::Router;
use crate::shell_system_keys::power_off::{PowerOff, ASKED_LINE};
use crate::shell_system_keys::system_key::{system_key, SystemKey};
use nonos_app_skeleton::KEY_POWER;

const KEYS: &str =
    include_str!("../../../../capsule_desktop_shell/src/server/handlers/system_keys.rs");
const ASK: &str =
    include_str!("../../../../capsule_desktop_shell/src/server/handlers/power_off.rs");

/// The router, pinned at pid 7, as the shell keeps it.
const ROUTER: u32 = 7;

#[test]
fn the_power_key_puts_up_the_confirmation_and_sends_nothing() {
    assert_eq!(system_key(KEY_POWER), Some(SystemKey::Power));
    assert!(KEYS.contains("SystemKey::Power => super::power_off::ask(ctx),"));
    let ask = &ASK[ASK.find("pub fn ask").unwrap()..ASK.find("pub fn click").unwrap()];
    assert!(!ask.contains("send("), "asking never sends");
    // Said once it is up, so a boot check reads that a press got here.
    assert!(ask.contains("debug_line_if_held(ASKED_LINE);"));
    assert_eq!(ASKED_LINE, b"[SHELL] power off asked: Power Off or Cancel\n");
    let mut p = PowerOff::default();
    assert!(!p.showing());
    p.ask();
    assert!(p.showing());
    p.ask();
    assert!(p.showing(), "a second press leaves the one confirmation up");
}

#[test]
fn only_the_routers_power_off_on_the_confirmation_sends_once() {
    let router = Router::Unknown.after_lookup(Some(ROUTER));
    assert!(router.frame(ROUTER + 1).is_none(), "a window's frame is no answer");
    let by = || router.frame(ROUTER).unwrap();

    let mut p = PowerOff::default();
    assert!(p.answer(by(), true).is_none(), "nothing asked, nothing sent");
    p.ask();
    assert!(p.answer(by(), false).is_none(), "Cancel sends nothing");
    assert!(!p.showing(), "and closes the confirmation");
    p.ask();
    assert!(p.answer(by(), true).is_some(), "Power Off sends");
    assert!(!p.showing());
    assert!(p.answer(by(), true).is_none(), "once");
}
