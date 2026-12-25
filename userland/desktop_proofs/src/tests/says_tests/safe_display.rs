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

//! A display on a safe mode (state/display_safe.rs): one notice for each
//! output newly lit on one, said in a toast whole, at start too, and none
//! while the compositor does not answer.

use crate::display_safe::{says_safe, NOTICE};
use crate::toast_state::toast::TOAST_TEXT_MAX;

#[test]
fn the_notice_fits_a_toast_and_says_what_happened() {
    let words = core::str::from_utf8(NOTICE).unwrap();
    assert_eq!(words, "Display details can't be read; using a safe mode");
    assert!(NOTICE.len() <= TOAST_TEXT_MAX, "cut in a toast");
}

#[test]
fn said_once_for_each_output_newly_on_a_safe_mode() {
    assert!(says_safe(None, 1), "already safe at start");
    assert!(!says_safe(None, 0));
    assert!(says_safe(Some(0), 1), "output 0 came to one");
    assert!(!says_safe(Some(1), 1), "still on it: once");
    assert!(says_safe(Some(1), 0b11), "another output came to one");
    assert!(!says_safe(Some(0b11), 0b10), "one left: nothing to say");
    assert!(says_safe(Some(0b10), 0b11), "back on one: said again");
}

#[test]
fn asked_each_tick_and_kept_only_from_an_answer() {
    let src = include_str!("../../../../capsule_desktop_shell/src/server/runner/refresh_clock.rs");
    assert!(src.contains("    safe_notice(ctx);\n"), "asked each tick");
    let body = &src[src.find("fn safe_notice").expect("notice")..];
    let none = body.find("else { return };").expect("no answer returns");
    let asked = body.find("if says_safe(ctx.readings.was_safe, now)").expect("asked");
    let kept = body.find("ctx.readings.was_safe = Some(now);").expect("kept");
    assert!(none < asked && asked < kept, "no answer keeps what was said last");
    assert!(body.contains("ctx.toasts.replace(NOTICE,"), "put up as one notice");
    let op = include_str!("../../../../capsule_desktop_shell/src/compositor_client/output_safe.rs");
    assert!(op.contains("const OP: u16 = 0x0026;"), "the compositor's OUTPUT_SAFE");
}
