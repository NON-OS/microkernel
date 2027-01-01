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

//! The click of the trackpad posted so that it always comes up: a release the
//! input queue had no room for is owed, and posted again each turn, or
//! before the next report, until the queue takes it.

use nonos_libc::{slice::surface::input_event_post, InputEvent, INPUT_KIND_BUTTON_UP};

use crate::count::Posts;
use crate::input::gesture::TouchActions;
use crate::input::publish_touch::publish_touch;

pub fn publish(posts: &mut Posts, actions: &TouchActions) {
    settle(posts);
    let failed = posts.post_failures;
    publish_touch(posts, actions);
    // Which event of the report was refused is not said. A release twice is
    // nothing to the one who has the click up already.
    posts.release_owed = match (actions.button_up, actions.button_down) {
        (true, _) => posts.post_failures != failed,
        // Down again: the release owed is that of this click now.
        (false, true) => false,
        (false, false) => posts.release_owed,
    };
}

/// Post the release owed, if there is one.
pub fn settle(posts: &mut Posts) {
    if posts.release_owed {
        let up = InputEvent {
            kind: INPUT_KIND_BUTTON_UP,
            flags: 0,
            code: 1,
            x: 0,
            y: 0,
            delta_x: 0,
            delta_y: 0,
            timestamp_ns: 0,
        };
        posts.release_owed = input_event_post(&up) < 0;
    }
}
