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

//! An interface read through its report descriptor. Each part of its
//! layout keeps its own state: its keyboard keys, its consumer and system
//! keys, and its pointer, so a media key report never releases a letter.

use crate::descriptors::report::{Layout, LEDS_REPORT_MAX, NONE};

use super::super::{Keyboard, Mouse, Tablet};
use super::keys::{keys_report, media_report};
use super::pointer::{pointer_report, Motion};
use super::read::split;

pub struct ReportDevice {
    layout: Layout,
    keys: Keyboard,
    media: [Keyboard; 2],
    mouse: Mouse,
    tablet: Tablet,
}

impl ReportDevice {
    pub fn new(layout: Layout) -> Self {
        let media = [Keyboard::new(), Keyboard::new()];
        let digitizer = layout.pointer.is_some_and(|p| p.tip != NONE || p.range != NONE);
        let tablet = if digitizer { Tablet::digitizer() } else { Tablet::new() };
        Self { layout, keys: Keyboard::new(), media, mouse: Mouse::new(), tablet }
    }

    /// Take one report: the parts of its report ID read it, the others are
    /// not touched by it.
    pub fn feed(&mut self, raw: &[u8]) {
        let Some((id, body)) = split(self.layout.ids, raw) else { return };
        if let Some(r) = self.layout.keys.filter(|k| k.id == id).and_then(|k| keys_report(&k, body))
        {
            self.keys.apply(r);
        }
        for (part, state) in self.layout.media.iter().zip(self.media.iter_mut()) {
            if let Some(r) = part.filter(|m| m.id == id).and_then(|m| media_report(&m, body)) {
                state.apply(r);
            }
        }
        match self.layout.pointer.filter(|p| p.id == id).and_then(|p| pointer_report(&p, body)) {
            Some(Motion::Relative(event)) => self.mouse.apply(event),
            Some(Motion::Absolute(report)) => self.tablet.apply(report),
            None => {}
        }
    }

    /// Whether Caps Lock is on, when the descriptor declares its light.
    pub fn caps(&self) -> Option<bool> {
        self.layout.leds.map(|_| self.keys.caps_lock)
    }

    /// The output report that shows `caps` on the light, in the layout the
    /// descriptor gives it: its report ID, its bytes and how many.
    pub fn light_report(&self, caps: bool) -> Option<(u8, [u8; LEDS_REPORT_MAX], usize)> {
        let leds = self.layout.leds?;
        let (bytes, n) = leds.report(self.layout.ids, caps)?;
        Some((leds.id, bytes, n))
    }

    pub fn tick(&mut self, now_ms: u64) {
        self.keys.tick(now_ms);
        self.media.iter_mut().for_each(|m| m.tick(now_ms));
        self.tablet.tick(now_ms);
    }

    /// Every part lets go of what it held. False while the input queue has
    /// refused a button release of its pointer (Mouse::release_all).
    pub fn release_all(&mut self) -> bool {
        self.keys.release_all();
        self.media.iter_mut().for_each(Keyboard::release_all);
        let mouse = self.mouse.release_all();
        mouse & self.tablet.release_all()
    }
}
