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

//! The trackpad, which speaks in two ways on one interface: as a mouse from
//! its descriptor on (mouse.rs), and in fingers once it gave its surface
//! (pad.rs). The first finger report ends the mouse, as both would move the
//! pointer twice.

use crate::count::Posts;
use crate::interface::Fed;
use crate::mouse::Mouse;
use crate::pad::Pad;
use crate::say;

#[derive(Default)]
pub struct Trackpad {
    /// Each with its interface.
    mouse: Option<(u8, Mouse)>,
    pad: Option<(u8, Pad)>,
}

impl Trackpad {
    /// Whether `descriptor` is that of a trackpad, read as a mouse from now on.
    pub fn describe(&mut self, iface: u8, descriptor: &[u8], posts: &mut Posts) -> bool {
        self.drop_mouse(Some(iface), posts);
        let Some(mouse) = Mouse::new(descriptor) else { return false };
        self.drop_mouse(None, posts);
        self.mouse = Some((iface, mouse));
        true
    }

    /// `iface` gave its surface: its finger reports can be read.
    pub fn surface(&mut self, iface: u8, answer: &[u8], posts: &mut Posts) {
        if let Some((_, mut before)) = self.pad.take() {
            before.release(posts);
        }
        self.pad = Pad::new(answer).map(|pad| (iface, pad));
        say::trackpad(self.pad.is_some());
    }

    /// None for a report of another interface. One that cannot be read lets
    /// the click go.
    pub fn feed(&mut self, iface: u8, raw: &[u8], typing: bool, posts: &mut Posts) -> Option<Fed> {
        let mut fed = None;
        if let Some((_, pad)) = self.pad.as_mut().filter(|(at, _)| *at == iface) {
            match pad.feed(raw, typing, posts) {
                Fed::NotOurs => fed = Some(Fed::NotOurs),
                Fed::Taken => {
                    self.drop_mouse(Some(iface), posts);
                    return Some(Fed::Taken);
                }
                Fed::Refused => {
                    pad.release(posts);
                    return Some(Fed::Refused);
                }
            }
        }
        let Some((_, mouse)) = self.mouse.as_mut().filter(|(at, _)| *at == iface) else {
            return fed;
        };
        let read = mouse.feed(raw, posts);
        if read == Fed::Refused {
            mouse.release(posts);
        }
        Some(read)
    }

    pub fn tick(&mut self, now_ms: u64, posts: &mut Posts) {
        if let Some((_, pad)) = &mut self.pad {
            pad.tick(now_ms, posts);
        }
    }

    pub fn release(&mut self, posts: &mut Posts) {
        if let Some((_, pad)) = &mut self.pad {
            pad.release(posts);
        }
        if let Some((_, mouse)) = &mut self.mouse {
            mouse.release(posts);
        }
    }

    /// Forget the mouse, that of `iface` alone when one is given, and let go
    /// what it held.
    fn drop_mouse(&mut self, iface: Option<u8>, posts: &mut Posts) {
        if let Some((_, mut mouse)) = self.mouse.take_if(|(at, _)| iface.is_none_or(|i| i == *at)) {
            mouse.release(posts);
        }
    }
}
