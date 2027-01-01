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

//! The buttons of the trackpad posted so that they always come up: a release
//! the input queue had no room for is owed, and posted again each turn, or
//! before the next report, until the queue takes it.

use nonos_libc::{
    slice::surface::input_event_post, InputEvent, INPUT_KIND_BUTTON_DOWN, INPUT_KIND_BUTTON_UP,
};

use crate::count::Posts;
use crate::input::gesture::TouchActions;
use crate::input::publish_touch::publish_touch;

const LEFT: u8 = 1;

pub fn publish(posts: &mut Posts, actions: &TouchActions) {
    settle(posts);
    let failed = posts.post_failures;
    publish_touch(posts, actions);
    // Which event of the report was refused is not said. A release twice is
    // nothing to the one who has the click up already.
    match (actions.button_up, actions.button_down) {
        (true, _) if posts.post_failures != failed => posts.release_owed |= LEFT,
        (false, false) => {}
        // Up, or down again: the release owed is that of this click now.
        _ => posts.release_owed &= !LEFT,
    }
}

/// Post the releases owed, if there are any.
pub fn settle(posts: &mut Posts) {
    for code in 1..=u8::BITS {
        if posts.release_owed & bit(code) != 0 {
            button(posts, code, false);
        }
    }
}

/// Post the button `code`, from 1 to 8, down or up; false when the queue
/// refused it, a release then being owed.
pub fn button(posts: &mut Posts, code: u32, down: bool) -> bool {
    let kind = if down { INPUT_KIND_BUTTON_DOWN } else { INPUT_KIND_BUTTON_UP };
    let ok = input_event_post(&InputEvent { kind, code, ..InputEvent::default() }) >= 0;
    match (down, ok) {
        (_, true) => posts.release_owed &= !bit(code),
        (false, false) => posts.release_owed |= bit(code),
        (true, false) => {}
    }
    ok
}

const fn bit(code: u32) -> u8 {
    1 << (code - 1)
}
