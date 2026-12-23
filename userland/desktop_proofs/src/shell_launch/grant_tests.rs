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
//! The shell grants an app focus at the window manager only while it handles
//! a person press or the request of another process for an open, once each
//! (capsule_desktop_shell state/person_input.rs): none outside, none after,
//! a second open in the same handling gets none, and the grant of a request goes
//! as OP_FOCUS_GRANT_PASSED, which the window manager holds only on the
//! the pass of focus holder. The token is per process, so one test drives it.

use super::person_input::{ends, press_begins, request_begins, take, Cause};

const FRAME: &str = include_str!("../../../capsule_desktop_shell/src/server/input/frame.rs");
const GRANT: &str = include_str!("../../../capsule_desktop_shell/src/wm_client/focus_grant.rs");
const DISPATCH: &str = include_str!("../../../capsule_desktop_shell/src/server/dispatch.rs");
const WAKE: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_wake.rs");

#[test]
fn each_handling_grants_once_with_its_own_cause() {
    assert_eq!(take(), None, "no handling, no grant");
    press_begins();
    assert_eq!(take(), Some(Cause::Press), "the open the press caused");
    assert_eq!(take(), None, "a second open in the same press");
    ends();
    request_begins(42);
    assert_eq!(take(), Some(Cause::Request(42)), "an open-with or launch, bound to who asked");
    assert_eq!(take(), None);
    ends();
    press_begins();
    ends();
    assert_eq!(take(), None, "a press that opened nothing leaves nothing for later");
    for _ in 0..1_000 {
        assert_eq!(take(), None, "between handlings nothing is armed");
    }
}

#[test]
fn the_token_is_armed_only_around_its_own_handling_and_a_request_s_grant_is_passed() {
    let begins = FRAME.find("person_input::press_begins()").expect("armed in the frame");
    let routed = FRAME.find("let done = route(ctx, by, buf, kind);").expect("handled");
    let ends = FRAME.find("person_input::ends();").expect("disarmed");
    assert!(FRAME.find("crate::server::lock::filter").expect("lock") < begins);
    assert!(FRAME.find("attention::filter").expect("attention") < begins);
    assert!(begins < routed && routed < ends);
    assert!(GRANT.contains("Some(person_input::Cause::Request(by)) => (OP_PASSED, Some(by)),"));
    assert!(
        GRANT.contains("tx[20..24].copy_from_slice(&by.to_le_bytes());"),
        "the requester leads the body"
    );
    assert!(GRANT.contains("const OP_PASSED: u16 = 0x0015;"));
    // A store app the launcher opens is granted before its focus frame too.
    let grant = WAKE.find("grant_running(pid)").expect("store apps are granted");
    assert!(grant < WAKE.find("ipc_send_to_pid(pid").expect("the focus frame"));
    for op in ["handlers::open_with::handle(", "handlers::launch_by_name::launch("] {
        let at = DISPATCH.find(op).expect(op);
        let before = &DISPATCH[..at];
        let armed = before.rfind("request_begins(sender_pid)");
        assert!(armed > before.rfind("ends()"), "{op} armed as its sender's request");
        assert!(DISPATCH[at..].find("person_input::ends();").is_some(), "{op} disarmed");
    }
}
