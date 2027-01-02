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

//! The battery, the charger and the lid as the SMC said them first, in one
//! line for the boot log: what each key gave, and that it was not read where
//! it gave nothing, never a number put in its place. Pure.

use super::smc_first_read::Line;
use super::smc_keys::Key;
use super::smc_lid_button::lid_closed;
use super::smc_value::Value;

const NOT_READ: &[u8] = b"not read";

pub fn battery_line(got: impl Fn(Key) -> Option<Value>) -> Line {
    let mut line = Line::new(b"battery ");
    match got(Key::Percent) {
        Some(Value::U8(p @ 0..=100)) => {
            let digits = [p / 100, p / 10 % 10, p % 10].map(|d| b'0' + d);
            let unused = usize::from(p < 100) + usize::from(p < 10);
            line.put(&digits[unused..]);
            line.put(b" %");
        }
        Some(_) => line.put(b"out of range"),
        None => line.put(NOT_READ),
    }
    line.put(b", charger ");
    line.put(match got(Key::External) {
        Some(Value::U32(0)) => b"out",
        Some(Value::U32(_)) => b"in",
        _ => NOT_READ,
    });
    line.put(b", lid ");
    line.put(match lid_closed(got(Key::Lid)) {
        Some(true) => b"closed",
        Some(false) => b"open",
        None => NOT_READ,
    });
    line
}
