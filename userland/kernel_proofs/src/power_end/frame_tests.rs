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

//! The boot framebuffer's part of the wipe: the frame from its own offset,
//! whole, or an answer that it was not zeroed.

use super::wipe_rule::{wipe, Frame};

fn zeroed(frame: Frame) -> (Option<(u64, usize)>, bool) {
    let mut at = None;
    let done = wipe(frame, |start, len| at = Some((start, len)));
    (at, done)
}

#[test]
fn a_frame_the_kernel_may_draw_on_is_zeroed_whole_from_its_offset() {
    let frame = Frame::Drawable { base: 0x4000_0000, offset: 0x1230, len: Some(1920 * 1080 * 4) };
    assert_eq!(zeroed(frame), (Some((0x4000_1230, 1920 * 1080 * 4)), true));
}

#[test]
fn a_frame_held_or_without_a_length_is_never_called_wiped() {
    assert_eq!(zeroed(Frame::Held), (None, false));
    assert_eq!(zeroed(Frame::Drawable { base: 1, offset: 2, len: None }), (None, false));
}

#[test]
fn no_frame_is_nothing_to_wipe() {
    assert_eq!(zeroed(Frame::Absent), (None, true));
}
