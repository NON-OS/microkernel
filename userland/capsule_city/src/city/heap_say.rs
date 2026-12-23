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

//! The City's heap, said on the serial line every five minutes the City is
//! open: `[CITY-HEAP] minute M used_kb=U`, and from minute 30 on also
//! `grew_kb=G`, what it holds now less what it held when it first said a
//! minute of 30 or more. A boot row reads the growth over the second half
//! hour against a bound (userland/city_proofs/boot/city-hour.steps); twelve
//! lines an hour keep the serial line quiet.

use alloc::format;
use alloc::string::String;

/// Minutes between two lines.
pub const EVERY_MIN: u64 = 5;
/// The minute growth is counted from.
pub const FROM_MIN: u64 = 30;

/// What has been said: the next minute to say, and the heap at the first
/// line said from FROM_MIN on.
#[derive(Default)]
pub struct HeapSay {
    next: u64,
    from_kb: Option<u64>,
}

impl HeapSay {
    /// The line to say when the City has been open `open_ms` and its heap
    /// holds `used` bytes, once for each five minutes; None between them.
    /// A minute missed (no frame painted in it) is said at the next frame,
    /// as the minute that frame is in.
    pub fn at(&mut self, open_ms: u64, used: usize) -> Option<String> {
        let minute = open_ms / 60_000;
        if minute < self.next {
            return None;
        }
        self.next = (minute / EVERY_MIN + 1) * EVERY_MIN;
        let used_kb = (used >> 10) as u64;
        if minute >= FROM_MIN && self.from_kb.is_none() {
            self.from_kb = Some(used_kb);
        }
        Some(match self.from_kb {
            Some(from) => {
                let grew = used_kb as i64 - from as i64;
                format!("[CITY-HEAP] minute {minute} used_kb={used_kb} grew_kb={grew}\n")
            }
            None => format!("[CITY-HEAP] minute {minute} used_kb={used_kb}\n"),
        })
    }
}
