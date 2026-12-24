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

//! What a battery's _BST got wrong, said once per battery so a fault that
//! firmware repeats at every reading is not a line at every reading: state
//! bits past those defined, ignored; and charging and discharging at once,
//! a firmware fault that leaves the direction unknown; and what its _BIF
//! or _BIX reports oddly (`info_odd`), in words a person reads; and a
//! battery the firmware would not let be read (`unread_words`).

use super::info_odd::{odd, odd_status, words, ALL};
use super::state::Battery;
use super::unread_words::{due, unread, words as unread_words, AGAIN, ALL as UNREAD};
use crate::sys::log::Line;

const RESERVED: u8 = 1;
const BOTH: u8 = 2;

pub fn tell(b: &mut Battery) {
    tell_unread(b);
    tell_info(b);
    let Some(s) = b.status else { return };
    if s.reserved != 0 && b.told & RESERVED == 0 {
        let line = Line::new(b"battery _BST: state bits past those defined, ignored: ");
        line.hex(u64::from(s.reserved)).end();
        b.told |= RESERVED;
    }
    if s.contradicts && b.told & BOTH == 0 {
        let fault = b"battery _BST: charging and discharging at once, a firmware fault; ";
        Line::new(fault).str(b"direction unknown, critical still heeded").end();
        b.told |= BOTH;
    }
}

fn tell_info(b: &mut Battery) {
    let bits = b.info.as_ref().map_or(0, odd) | b.status.as_ref().map_or(0, odd_status);
    for bit in ALL {
        if bits & bit != 0 && b.told & bit == 0 {
            Line::new(words(bit)).end();
            b.told |= bit;
        }
    }
}

fn tell_unread(b: &mut Battery) {
    let now = unread(b.unread, b.present, b.info.is_some(), b.status.is_some());
    let (say, again, said) = due(now, b.unread_said);
    for bit in UNREAD.into_iter().filter(|bit| say & bit != 0) {
        Line::new(unread_words(bit)).end();
    }
    if again {
        Line::new(AGAIN).end();
    }
    b.unread_said = said;
}
