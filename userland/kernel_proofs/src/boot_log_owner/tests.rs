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

//! The log has the panel until userspace draws, and only a fatal line after.

use super::owner::{disable_display, draws_fatal, has_screen, on_screen, yield_screen};
use super::state::{DISPLAY_ENABLED, HAS_SCREEN, LOG_Y, MIN_LOG_Y};
use std::sync::atomic::Ordering::SeqCst;

const BLIT: &str = include_str!("../../../../src/syscall/dispatch/router/graphics_present/blit.rs");
const RENDER: &str = include_str!("../../../../src/sys/boot_log/render.rs");

/// One test, as the flags are statics: a boot runs through them once.
#[test]
fn the_first_frame_ends_the_log_and_keeps_a_fatal_line() {
    yield_screen();
    DISPLAY_ENABLED.store(true, SeqCst);
    assert!(on_screen() && !has_screen() && !draws_fatal(), "on, but not mapped yet");
    HAS_SCREEN.store(true, SeqCst);
    assert!(has_screen() && draws_fatal(), "a frame before the log had the panel ended it");
    MIN_LOG_Y.store(48, SeqCst);
    LOG_Y.store(900, SeqCst);
    yield_screen();
    assert!(!on_screen() && !has_screen(), "the log draws over the desktop");
    assert!(draws_fatal(), "a fatal line is lost");
    assert_eq!(LOG_Y.load(SeqCst), 48, "a fatal line starts at the top");
    LOG_Y.store(84, SeqCst);
    yield_screen();
    assert_eq!(LOG_Y.load(SeqCst), 84, "a later frame drew the next fatal line over this one");
    disable_display();
    assert!(!draws_fatal(), "a stop screen is drawn over");
}

#[test]
fn a_present_takes_the_panel_before_its_first_pixel() {
    let ends = BLIT.find("boot_log::yield_screen();").expect("the present ends the log");
    assert!(ends < BLIT.find("super::store::store(").expect("the pixels"));
    assert!(BLIT.rfind("return SyscallResult::success(0);").is_some_and(|r| r < ends));
}

#[test]
fn every_line_asks_who_has_the_panel() {
    let asks = "if tag == FATAL { super::owner::draws_fatal() } else { super::has_screen() };";
    let asked = RENDER.find(asks).expect("write_line asks");
    assert!(asked < RENDER.find("drawable()").expect("the draw"));
}
