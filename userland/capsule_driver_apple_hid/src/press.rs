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

//! Which button a press of the trackpad is. The pad has one switch under all
//! of it, so the fingers on it say: two are the right button, held for as
//! long as the press is, and any other number the left one. What was pressed
//! is what comes up, whatever the fingers do in between.

use crate::click::{button, publish, settle};
use crate::count::Posts;
use crate::input::dropped;
use crate::input::gesture::TouchActions;
use crate::input::publish_touch::publish_touch;

/// The right button, as a mouse numbers it.
const RIGHT: u32 = 2;

#[derive(Default)]
pub struct Press {
    /// Fingers on the pad in the last report, palms and thumbs left out.
    pub fingers: usize,
    /// The press under way is of the right button.
    right: bool,
}

impl Press {
    /// Post `actions`, a press of two fingers as the right button.
    pub fn post(&mut self, mut actions: TouchActions, posts: &mut Posts) {
        let (down, up) = (actions.button_down, actions.button_up);
        // A tap is posted once its finger is gone, so it is never the right.
        if down {
            self.right = self.fingers == 2;
        }
        if !(self.right && (down || up)) {
            return publish(posts, &actions);
        }
        settle(posts);
        (actions.button_down, actions.button_up) = (false, false);
        publish_touch(posts, &actions);
        let ok = button(posts, RIGHT, down);
        dropped::note(posts, ok);
    }
}
