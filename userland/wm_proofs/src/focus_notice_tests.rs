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
//! Subscribers hear that focus moved whenever it did, by whatever path:
//! the rule, and the run loop asking it after every request and every
//! sweep of dead processes.

use crate::focus::model::FocusedRef;
use crate::focus::notice::{focus_notice, keys_line};

const RUN: &str = include_str!("../../capsule_wm/src/server/runner/run.rs");

fn at(owner_pid: u32, window_id: u32) -> Option<FocusedRef> {
    Some(FocusedRef { owner_pid, window_id })
}

#[test]
fn a_move_is_told_and_no_move_is_not() {
    assert_eq!(focus_notice(at(40, 7), at(40, 7)), None);
    assert_eq!(focus_notice(None, None), None);
    assert_eq!(focus_notice(at(40, 7), at(41, 9)), Some((41, 9)));
    assert_eq!(focus_notice(at(40, 7), at(40, 8)), Some((40, 8)), "another window");
    assert_eq!(focus_notice(None, at(41, 9)), Some((41, 9)));
    assert_eq!(focus_notice(at(40, 7), None), Some((0, 0)), "nothing has focus");
}

#[test]
fn the_loop_tells_after_every_request_and_sweep() {
    for step in ["sweep_dead(&mut ctx);", "dispatch(&mut ctx, sender_pid, req, body, &mut tx);"] {
        let at = RUN.find(step).expect(step);
        let before = &RUN[..at];
        let after = &RUN[at + step.len()..];
        let was = before.rfind("let was = ctx.focus.current();").expect("read before");
        assert!(at - was < 80, "{step}: read just before");
        // The waiting focus questions are answered first (focus_order_model_tests).
        let after = after.trim_start();
        let questions = "answer_waiting(&mut ctx, &mut held, &mut ahead, &mut tx);";
        assert!(after.starts_with(questions), "{step}");
        let after = after[questions.len()..].trim_start();
        assert!(after.starts_with("tell_if_moved(&mut ctx, was);"), "{step}");
    }
}

#[test]
fn each_move_says_which_window_takes_the_keys() {
    assert_eq!(keys_line((41, 9)), "[WM] keys to pid 41 window 9\n");
    assert_eq!(keys_line((0, 0)), "[WM] keys to no window\n");
    let notify = include_str!("../../capsule_wm/src/server/focus_notify.rs");
    let said = notify.find("keys_line((pid, window_id))").expect("said on each move");
    assert!(said < notify.find("broadcast(").expect("the broadcast"), "before the apps hear of it");
}
