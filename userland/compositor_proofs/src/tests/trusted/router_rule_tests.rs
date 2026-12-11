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

//! The pointer and idleness answer only the input router: OP_CURSOR_UPDATE
//! and OP_IDLE_BLANK from any other sender, or from anyone while no router
//! is registered, are refused (NKA-2026-133).

use crate::state::router_rule::{admits, ROUTER};

#[test]
fn only_the_router_s_pid_is_admitted() {
    let pids = [0u32, 1, 7, 40, 41, u32::MAX];
    for router in core::iter::once(None).chain(pids.map(Some)) {
        for sender in pids {
            let want = sender != 0 && router == Some(sender);
            assert_eq!(admits(sender, router), want, "{sender} {router:?}");
        }
    }
    assert_eq!(ROUTER, b"input_router");
}

#[test]
fn both_handlers_ask_before_they_touch_the_canvas() {
    let cursor = include_str!("../../../../compositor/src/server/handlers/cursor_update.rs");
    let at = |s: &str| cursor.find(s).unwrap_or(usize::MAX);
    assert!(at("if !admits(sender_pid, router_pid())") < at("E_PERM, tx)"));
    assert!(at("E_PERM, tx)") < at("ctx.cursor.update("));
    let blank = include_str!("../../../../compositor/src/server/handlers/idle_blank.rs");
    let at = |s: &str| blank.find(s).unwrap_or(usize::MAX);
    assert!(at("if !admits(sender, router_pid())") < at("ctx.dark_for.idle = blank"));
}
