// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The shell's save now (capsule_desktop_shell/src/keep_client.rs): asked
//! once the screen is covered and before Power Off is sent, each time with
//! the wait its reason names, so a personality that hangs holds up neither.

const CLIENT: &str = include_str!("../../../capsule_desktop_shell/src/keep_client.rs");
const LOCK: &str = include_str!("../../../capsule_desktop_shell/src/server/lock/mod.rs");
const POWER_OFF: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/power_off.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("{head} is not there"));
    let rest = &src[at..];
    &rest[..rest.find("\n}\n").map_or(rest.len(), |n| n + 3)]
}

#[test]
fn power_off_is_sent_after_the_save_and_whatever_it_said() {
    let answer = body(POWER_OFF, "pub fn answer(");
    let save = answer.find("keep_client::save_now(nonos_serve_wire::save::WHY_POWER_OFF)");
    let send = answer.find("send(go, rid)");
    assert!(save.is_some() && send.is_some());
    assert!(save < send, "saved first");
    assert!(
        answer.contains("let _ = crate::keep_client::save_now("),
        "its answer waits on nothing"
    );
}

#[test]
fn power_off_says_what_it_does_before_it_waits() {
    let answer = body(POWER_OFF, "pub fn answer(");
    let said = answer.find("ctx.toasts.push_held(POWERING_OFF, NotifyLevel::Info");
    let shown = answer.find("crate::render::sync_toast_layer(ctx);");
    let keep = answer.find("nonos_policy_client::keep_now(");
    let cancel = answer.find("let Some(go) = go else { return };");
    assert!(said.is_some() && shown.is_some() && keep.is_some() && cancel.is_some());
    assert!(cancel < said, "Cancel says nothing");
    assert!(said < shown && shown < keep, "shown before the first wait");
    let words = include_str!("../../../capsule_desktop_shell/src/state/power_off.rs");
    assert!(words.contains(
        "pub const POWERING_OFF: &[u8] = b\"Saving what this computer keeps, then powering off\";"
    ));
}

#[test]
fn a_lock_covers_the_screen_before_it_saves() {
    let cover = body(LOCK, "pub(crate) fn cover(");
    let covered = cover.find("ctx.lock.screen.lock()").unwrap();
    let save = cover.find("keep_client::save_now(nonos_serve_wire::save::WHY_LOCK)").unwrap();
    assert!(covered < save);
}

#[test]
fn the_shell_waits_no_longer_than_its_reason_names() {
    let call = body(CLIENT, "pub fn save_now(");
    assert!(call.contains("ipc_call(port as u64, &save_request(why), &mut rx, wait_ms(why))"));
    assert_eq!(call.matches("ipc_call(").count(), 1, "asked once");
    assert!(CLIENT.contains("const RUN_ROLE: &[u8] = b\"app.linux.run\";"));
}

const POLICY_KEEP: &str = include_str!("../../../policy_client/src/keep.rs");

#[test]
fn power_off_asks_the_settings_kept_before_it_is_sent() {
    let answer = body(POWER_OFF, "pub fn answer(");
    let keep = answer.find("let _ = nonos_policy_client::keep_now(ctx.ports.policy_port);");
    let save = answer.find("keep_client::save_now(nonos_serve_wire::save::WHY_POWER_OFF)");
    let send = answer.find("send(go, rid)");
    assert!(keep.is_some() && save.is_some() && send.is_some());
    assert!(keep < save && save < send, "kept first, and its answer waits on nothing");
    assert!(answer.contains("if ctx.ports.policy_port != 0 {"), "no store, no ask");
}

#[test]
fn the_settings_keep_is_one_call_within_its_wait() {
    let call = body(POLICY_KEEP, "pub fn keep_now(");
    assert!(call.contains("call_within(port, OP_KEEP, 0, 0, &mut rx, KEEP_WAIT_MS)"));
    assert_eq!(call.matches("call_within(").count(), 1, "asked once");
    assert!(
        POLICY_KEEP.contains("pub const KEEP_WAIT_MS: u64 = 3_000;"),
        "within the power-off wait"
    );
}
