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

//! An app waits for a desktop service no longer than `CALL_WAIT_MS`, says
//! the service and the op of a call with no answer, and makes such a call
//! once more only for an op safe to repeat. A present with no answer holds
//! its buffer as the compositor's (compositor_proofs swap/late_tests.rs).
//! With no bound, one answer lost or never sent held an app for good.

use super::answer::{answer, service, tries, CALL_WAIT_MS, NO_ANSWER};
use super::constants::{
    HDR_LEN, NCLP_MAGIC, NCMP_MAGIC, NINP_MAGIC, NIRS_MAGIC, NWMP_MAGIC, VERSION,
};

const WIRE: &str = "../../../app_skeleton/src/";

fn src(path: &str) -> String {
    let at = format!("{}/src/app_calls/{WIRE}{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn a_call_with_no_answer_in_time_is_told_from_one_that_failed() {
    assert_eq!(CALL_WAIT_MS, 5_000);
    assert_eq!(answer(-110), Err(NO_ANSWER));
    assert_eq!(answer(-1), Err("ipc call failed"));
    assert_eq!(answer((HDR_LEN + 3) as i64), Err("ipc call failed"), "no status");
    assert_eq!(answer((HDR_LEN + 4) as i64), Ok(HDR_LEN + 4));
    assert_eq!(VERSION, 1);
}

#[test]
fn the_line_names_each_service() {
    assert_eq!(service(NCMP_MAGIC), b"compositor");
    assert_eq!(service(NWMP_MAGIC), b"wm");
    assert_eq!(service(NIRS_MAGIC), b"input_router");
    assert_eq!(service(NINP_MAGIC), b"input");
    assert_eq!(service(NCLP_MAGIC), b"clipboard");
    assert_eq!((tries(false), tries(true)), (1, 2));
}

#[test]
fn every_call_is_held_to_the_bound_and_says_one_with_no_answer() {
    let call = src("wire/call.rs");
    assert!(call.contains("answer(ipc_call(port as u64, &tx, &mut rx[..], CALL_WAIT_MS))"));
    assert!(call.contains("if got != Err(NO_ANSWER) {\n            return got;\n        }\n        say_missed(magic, op);"));
    for path in ["wire/call.rs", "wire/call_payload.rs"] {
        assert!(!src(path).contains("ipc_call(port as u64, &tx, &mut rx[..], 0)"), "{path}");
    }
}

/// Ops made once more: reads, and ops the service keys by what they name
/// (wm opens a window id it shows already as that window: its
/// window_open/handle.rs; input_router upserts a subscription). An op that
/// makes or moves something on each call is made once.
#[test]
fn only_an_op_safe_to_repeat_is_made_once_more() {
    let again = [
        "clients/wm/open.rs",
        "clients/wm/raise.rs",
        "clients/wm/focus.rs",
        "clients/wm/move_window.rs",
        "clients/wm/place.rs",
        "clients/wm/resize.rs",
        "clients/wm/bottom_band.rs",
        "clients/compositor/healthcheck.rs",
        "clients/compositor/display_info.rs",
        "clients/compositor/frame_time.rs",
        "clients/compositor/scanout_peer.rs",
        "clients/compositor/cursor_shape.rs",
        "clients/clipboard/generation.rs",
        "clients/clipboard/paste.rs",
        "clients/input_router/subscribe.rs",
    ];
    let once = [
        "clients/wm/popup.rs",
        "clients/wm/close.rs",
        "clients/wm/minimize.rs",
        "clients/wm/maximize.rs",
        "clients/wm/hand.rs",
        "clients/wm/pass.rs",
        "clients/compositor/present.rs",
        "clients/compositor/content.rs",
        "clients/compositor/damage_commit.rs",
        "clients/compositor/scene_submit.rs",
        "clients/compositor/scene_submit_layer.rs",
        "clients/compositor/scene_remove.rs",
        "clients/compositor/scene_remove_layer.rs",
        "clients/clipboard/copy.rs",
        "clients/clipboard/clear.rs",
        "clients/clipboard/clear_if.rs",
    ];
    for path in again {
        assert!(src(path).contains("_again("), "{path} is safe to repeat");
    }
    for path in once {
        assert!(!src(path).contains("_again("), "{path} is made once");
    }
    let wm_open = src("../../capsule_wm/src/server/handlers/window_open/handle.rs");
    assert!(
        wm_open.contains("if let Some(existing) = ctx.windows.find_mut(sender_pid, window_id) {")
    );
}

#[test]
fn a_present_with_no_answer_holds_its_buffer() {
    let present = src("runner/present_frame.rs");
    assert!(present.contains(
        "        Err(NO_ANSWER) => {\n            let _ = binding.swap.ran_out(pending);\n            false\n        }"
    ));
    assert!(present
        .contains("        Err(_) => {\n            let _ = binding.swap.settle(pending, false);"));
}
