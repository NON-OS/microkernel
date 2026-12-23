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

//! The value of an SMC key from its answer, with the types Asahi Linux reads
//! (AsahiLinux/linux at 8488d50bbc52, include/linux/mfd/macsmc.h): integers
//! of 1, 2 and 4 bytes and a flag byte, in the low bytes of the data word. A
//! size other than that of the type is no value, never a shorter or a
//! padded number. Pure.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Flag,
    U8,
    U16,
    U32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Flag(bool),
    U8(u8),
    U16(u16),
    U32(u32),
}

impl Kind {
    pub const fn size(self) -> usize {
        match self {
            Kind::Flag | Kind::U8 => 1,
            Kind::U16 => 2,
            Kind::U32 => 4,
        }
    }

    /// The value in an answer: `size` and `data` as the SMC gave them.
    pub fn from_answer(self, size: u8, data: u32) -> Option<Value> {
        let value = match self {
            // Any byte but 0 is set, as Linux reads a flag.
            Kind::Flag => Value::Flag(data as u8 != 0),
            Kind::U8 => Value::U8(data as u8),
            Kind::U16 => Value::U16(data as u16),
            Kind::U32 => Value::U32(data),
        };
        (usize::from(size) == self.size()).then_some(value)
    }
}
