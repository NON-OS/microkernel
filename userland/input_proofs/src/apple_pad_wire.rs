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

//! An Apple trackpad behind MTP as the tests play it: its reports and the
//! reply that gives its range, laid out from the record of
//! AsahiLinux/linux at 8488d50bbc52, drivers/hid/hid-magicmouse.c, with
//! every offset written here by hand and none taken from the decoder.

use nonos_hid_decode::apple_pad::Surface;

/// One contact, as the pad would know it.
#[derive(Clone, Copy)]
pub(super) struct Touch {
    pub id: u8,
    pub state: u8,
    pub kind: u8,
    pub x: i16,
    pub y: i16,
    pub size: i16,
    pub width: i16,
    pub pressure: i16,
}

/// An ordinary fingertip, touching.
pub(super) fn tip(id: u8, x: i16, y: i16) -> Touch {
    Touch { id, state: 4, kind: 2, x, y, size: 300, width: 205, pressure: 100 }
}

/// A contact the firmware calls a palm.
pub(super) fn palm(id: u8, x: i16, y: i16) -> Touch {
    Touch { kind: 7, ..tip(id, x, y) }
}

fn put(out: &mut [u8], at: usize, v: i16) {
    out[at] = v as u8;
    out[at + 1] = (v >> 8) as u8;
}

/// The 30 bytes of one contact. The fields no test varies hold values that
/// all differ, so one read from the place of another shows.
pub(super) fn record(t: &Touch) -> [u8; 30] {
    let mut b = [0xeeu8; 30];
    (b[0], b[1], b[2], b[3]) = (t.id, t.state, t.kind, 0xff);
    let words = [
        (4, t.x),
        (6, t.y),
        (8, -11),
        (10, 12),
        (12, 1301),
        (14, 1402),
        (16, 16384),
        (18, t.size),
        (20, t.width),
        (26, t.pressure),
    ];
    words.iter().for_each(|&(at, v)| put(&mut b, at, v));
    b
}

/// A whole report: 38 bytes of header, then a record for each contact.
/// The bytes nobody has named are 0xaa.
pub(super) fn report(buttons: u8, touches: &[Touch]) -> Vec<u8> {
    let mut out = vec![0xaau8; 38];
    out[0] = 0x75;
    out[22] = touches.len() as u8;
    out[23] = buttons;
    touches.iter().for_each(|t| out.extend(record(t)));
    out
}

/// The reply to the range request: least x and y, greatest x and y.
pub(super) fn range(min: (i16, i16), max: (i16, i16)) -> Vec<u8> {
    let mut out = vec![0xaau8; 17];
    out[0] = 0xd9;
    let words = [(9, min.0), (11, min.1), (13, max.0), (15, max.1)];
    words.iter().for_each(|&(at, v)| put(&mut out, at, v));
    out
}

/// A pad made up for the tests, 4000 by 2000, its range not even about 0.
pub(super) fn pad() -> Surface {
    Surface::parse(&range((-1000, -500), (3000, 1500))).expect("a range")
}
