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
//! Who may hold the screen awake (NKA-2026-116): over every sender and
//! focus in a range of pids, an inhibit is taken only by the process whose
//! window has focus, never by pid 0, and let go by anyone; and the router
//! handler asks the window manager and refuses before the table is touched.

use crate::state::idle::inhibit::may_inhibit;

const HANDLER: &str = include_str!("../../capsule_input_router/src/server/handlers/idle_inhibit.rs");

#[test]
fn only_the_focused_process_takes_an_inhibit() {
    for sender in 0..64u32 {
        for focused in 0..64u32 {
            assert_eq!(may_inhibit(true, sender, focused), sender != 0 && sender == focused, "{sender} {focused}");
            assert!(may_inhibit(false, sender, focused), "letting go: {sender} {focused}");
        }
    }
}

#[test]
fn the_handler_refuses_before_the_table() {
    let ask = HANDLER.find("crate::route::focus_now::focus_now(ctx)").expect("the focus asked");
    let refuse = HANDLER.find("if !may_inhibit(on, sender_pid, focused) {").expect("the refusal");
    let take = HANDLER.find("ctx.idle.inhibit(sender_pid, on)").expect("the table");
    assert!(ask < refuse && refuse < take);
    assert!(HANDLER[refuse..take].contains("E_ACCES"));
}
