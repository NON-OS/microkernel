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
