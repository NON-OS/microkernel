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

//! The trackpad: its multitouch reports read by nonos_hid_decode, then the
//! gesture engine of the I2C touchpad driver, and what that posts.

use nonos_hid_decode::apple_pad::{Report, Sample, Surface, Tracker, REPORT_ID};

use crate::count::Posts;
use crate::input::gesture::{TouchActions, TouchGesture};
use crate::interface::Fed;
use crate::press::Press;

/// The engine takes a press or a release of the click once two samples
/// agree, as it was made for a pad that is read over and over. This one
/// falls silent with nothing on it, so its last word stands after this long.
const SETTLE_MS: u64 = 40;

pub struct Pad {
    tracker: Tracker,
    gesture: TouchGesture,
    last: Sample,
    press: Press,
    /// When the click was first seen to differ from the last report.
    unsettled: Option<u64>,
    /// The finger down is no tap: it landed before reports were lost, or
    /// keys were typed while it was there.
    no_tap: bool,
}

impl Pad {
    /// None when `answer`, to the request for its surface, gives none.
    pub fn new(answer: &[u8]) -> Option<Self> {
        Some(Self {
            tracker: Tracker::new(Surface::parse(answer)?),
            gesture: TouchGesture::default(),
            last: Sample::default(),
            press: Press::default(),
            unsettled: None,
            no_tap: false,
        })
    }

    pub fn feed(&mut self, raw: &[u8], typing: bool, posts: &mut Posts) -> Fed {
        if raw.first() != Some(&REPORT_ID) {
            return Fed::NotOurs;
        }
        let Some(report) = Report::parse(raw) else { return Fed::Refused };
        self.last = self.tracker.step(&report);
        self.press.fingers = self.tracker.fingers(&report);
        self.unsettled = None;
        self.no_tap |= typing;
        self.feel(posts);
        Fed::Taken
    }

    pub fn tick(&mut self, now_ms: u64, posts: &mut Posts) {
        if self.last.button == self.gesture.was_button {
            return;
        }
        let since = *self.unsettled.get_or_insert(now_ms);
        if now_ms.saturating_sub(since) >= SETTLE_MS {
            self.unsettled = None;
            self.feel(posts);
        }
    }

    /// What the fingers do is no longer known: a click held comes up, and
    /// the next report starts anew. Its finger may be the one from before.
    pub fn release(&mut self, posts: &mut Posts) {
        if self.gesture.was_button {
            let up = TouchActions { button_up: true, ..TouchActions::default() };
            self.press.post(up, posts);
        }
        self.no_tap |= self.last.tip;
        self.gesture = TouchGesture::default();
        self.last = Sample::default();
    }

    fn feel(&mut self, posts: &mut Posts) {
        let mut actions = self.gesture.on_touch(&self.last);
        if self.no_tap {
            // A tap is both edges of the button at once, or the right one.
            if actions.button_down && actions.button_up {
                (actions.button_down, actions.button_up) = (false, false);
            }
            actions.secondary = false;
            self.no_tap = self.last.tip;
        }
        self.press.post(actions, posts);
    }
}
