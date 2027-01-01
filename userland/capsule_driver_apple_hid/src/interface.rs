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

//! One interface of the keyboard, read through its report descriptor. Its
//! letter keys and its media keys are held apart, so a report of one never
//! releases a key of the other.

use nonos_hid_decode::boot_report::BootReport;
use nonos_hid_decode::report::{parse, Keys, Layout};

use crate::hid::keyboard::Keyboard;
use crate::hid::report::read::split;
use crate::hid::report::{keys_report, media_report};

/// What became of a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fed {
    Taken,
    /// Its report ID names nothing this driver reads.
    NotOurs,
    /// Too short for the fields its descriptor gives it.
    Refused,
}

pub struct Interface {
    pub(crate) layout: Layout,
    pub(crate) keys: Keyboard,
    media: [Keyboard; 2],
}

impl Interface {
    /// None for a descriptor that cannot be read or that has no keys, as
    /// that of the trackpad, which pad.rs reads.
    pub fn new(descriptor: &[u8]) -> Option<Self> {
        let layout = parse(descriptor).ok()?;
        let any = layout.keys.is_some() || layout.media.iter().any(Option::is_some);
        any.then(|| Self { layout, keys: Keyboard::new(), media: Default::default() })
    }

    pub fn feed(&mut self, raw: &[u8]) -> Fed {
        self.feed_as(raw, |_, _, report| Some(report))
    }

    /// `feed`, with every report of keys what `meant` makes of it and of the
    /// bytes it was read from; None refuses it.
    pub fn feed_as(
        &mut self,
        raw: &[u8],
        mut meant: impl FnMut(&Keys, &[u8], BootReport) -> Option<BootReport>,
    ) -> Fed {
        let Some((id, body)) = split(self.layout.ids, raw) else { return Fed::Refused };
        let mut fed = Fed::NotOurs;
        if let Some(k) = self.layout.keys.filter(|k| k.id == id) {
            let report = keys_report(&k, body).and_then(|report| meant(&k, body, report));
            let Some(report) = report else { return Fed::Refused };
            self.keys.apply(report);
            fed = Fed::Taken;
        }
        for (part, held) in self.layout.media.iter().zip(self.media.iter_mut()) {
            let Some(m) = part.filter(|m| m.id == id) else { continue };
            let Some(report) = media_report(&m, body) else { return Fed::Refused };
            held.apply(report);
            fed = Fed::Taken;
        }
        fed
    }

    /// Press the held key again when its repeat is due.
    pub fn tick(&mut self, now_ms: u64) {
        self.keys.tick(now_ms);
        self.media.iter_mut().for_each(|m| m.tick(now_ms));
    }

    pub fn release_all(&mut self) {
        self.keys.release_all();
        self.media.iter_mut().for_each(Keyboard::release_all);
    }
}
