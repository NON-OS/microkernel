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

//! One multitouch report: a header of 38 bytes, then the fingers.
//!
//! The layout: AsahiLinux/linux at 8488d50bbc52,
//! drivers/hid/hid-magicmouse.c, struct tp_header (the finger count at byte
//! 22, the buttons at 23) and magicmouse_raw_event_mtp (the checks on the
//! length, and bit 0 of the buttons as the click). A comment there says 46
//! bytes of prefix; that is the header and the 8 bytes a pad on SPI sends
//! before it, which MTP does not send.

use super::finger::{Finger, FINGER_LEN};

/// The ID of the report, its first byte: MTP_REPORT_ID of the same file.
pub const REPORT_ID: u8 = 0x75;
pub const HEADER_LEN: usize = 38;
/// Fingers a report may carry: MAX_CONTACTS of the same file.
pub const MAX_FINGERS: usize = 16;

const COUNT_AT: usize = 22;
const BUTTONS_AT: usize = 23;
const CLICK: u8 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Report {
    /// The pad is pressed.
    pub button: bool,
    fingers: [Finger; MAX_FINGERS],
    n: usize,
}

impl Report {
    /// The report `bytes` hold, its id first. `None`, and nothing of it
    /// kept, for another id, a length that is not the header and whole
    /// fingers, more than `MAX_FINGERS` of them, fewer than the header
    /// counts, or two fingers down under one id. Fingers past those the
    /// header counts are allowed, as Linux allows them, and not read.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let (header, body) = bytes.split_first_chunk::<HEADER_LEN>()?;
        let (records, rest) = body.as_chunks::<FINGER_LEN>();
        let n = usize::from(header[COUNT_AT]);
        if header[0] != REPORT_ID || !rest.is_empty() || records.len() > MAX_FINGERS {
            return None;
        }
        let mut fingers = [Finger::default(); MAX_FINGERS];
        for (f, record) in fingers.iter_mut().zip(records.get(..n)?) {
            *f = Finger::read(record);
        }
        let report = Self { button: header[BUTTONS_AT] & CLICK != 0, fingers, n };
        report.ids_differ().then_some(report)
    }

    /// Every finger the header counts, down or not.
    pub fn fingers(&self) -> &[Finger] {
        &self.fingers[..self.n]
    }

    /// The fingers that touch the pad.
    pub fn down(&self) -> impl Iterator<Item = &Finger> {
        self.fingers().iter().filter(|f| f.down())
    }

    fn ids_differ(&self) -> bool {
        self.down().enumerate().all(|(i, f)| self.down().skip(i + 1).all(|g| g.id != f.id))
    }
}
