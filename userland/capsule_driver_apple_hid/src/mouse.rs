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

//! The trackpad as the mouse its descriptor also declares: moves and up to
//! five buttons under a report ID of their own, with no finger in them. It is
//! what the pad speaks before its finger reports are switched on, so the
//! pointer moves and clicks even if that never happens.

use nonos_hid_decode::button_changes::button_changes;
use nonos_hid_decode::report::{parse_trackpad, Field, Pointer};
use nonos_libc::{
    slice::surface::input_event_post, InputEvent, INPUT_KIND_BUTTON_DOWN, INPUT_KIND_BUTTON_UP,
    INPUT_KIND_POINTER_REL,
};

use crate::count::Posts;
use crate::hid::report::read::{flag, value};
use crate::input::dropped;
use crate::interface::Fed;

pub struct Mouse {
    layout: Pointer,
    /// The buttons the input queue was told are down.
    down: u8,
}

impl Mouse {
    /// None for a descriptor with no relative pointer, or with one that has
    /// no report ID to tell its reports from those of the fingers.
    pub fn new(descriptor: &[u8]) -> Option<Self> {
        let layout = parse_trackpad(descriptor).ok()?;
        let pointer = layout.pointer.filter(|p| layout.ids && p.x.is_some_and(|x| x.relative))?;
        Some(Self { layout: pointer, down: 0 })
    }

    pub fn feed(&mut self, raw: &[u8], posts: &mut Posts) -> Fed {
        let Some((_, body)) = raw.split_first().filter(|r| *r.0 == self.layout.id) else {
            return Fed::NotOurs;
        };
        let Some((delta_x, delta_y, buttons)) = self.read(body) else { return Fed::Refused };
        let mut ok = true;
        if (delta_x, delta_y) != (0, 0) {
            ok = post(InputEvent {
                kind: INPUT_KIND_POINTER_REL,
                delta_x,
                delta_y,
                ..Default::default()
            });
        }
        ok &= self.press(buttons);
        dropped::note(posts, ok);
        Fed::Taken
    }

    pub fn release(&mut self, posts: &mut Posts) {
        if self.down != 0 {
            let ok = self.press(0);
            dropped::note(posts, ok);
        }
    }

    /// None when the report is too short for a field of it.
    fn read(&self, body: &[u8]) -> Option<(i32, i32, u8)> {
        let axis = |f: Field| value(body, f.at, f.size, f.min);
        let (x, y) = (axis(self.layout.x?)?, axis(self.layout.y?)?);
        let mut buttons = 0;
        for (i, &at) in self.layout.buttons.iter().enumerate() {
            buttons |= u8::from(flag(body, at)?) << i;
        }
        let near = |v: i64| v.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i32;
        Some((near(x), near(y), buttons))
    }

    /// Post each button that changed. One the queue refused is kept as it
    /// was, so the next report posts it again.
    fn press(&mut self, buttons: u8) -> bool {
        let mut told = buttons;
        button_changes(self.down, buttons, u8::MAX, |code, down| {
            let kind = if down { INPUT_KIND_BUTTON_DOWN } else { INPUT_KIND_BUTTON_UP };
            if !post(InputEvent { kind, code, ..Default::default() }) {
                told ^= 1 << (code - 1);
            }
        });
        self.down = told;
        told == buttons
    }
}

fn post(event: InputEvent) -> bool {
    input_event_post(&event) >= 0
}
