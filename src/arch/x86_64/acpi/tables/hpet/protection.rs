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

//! The HPET table's page protection byte: the guarantee firmware gives that
//! no other register shares the block's 4 KiB or 64 KiB page.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageProtection {
    NoGuarantee,
    Protected4K,
    Protected64K,
    Unknown(u8),
}

impl PageProtection {
    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::NoGuarantee,
            1 => Self::Protected4K,
            2 => Self::Protected64K,
            v => Self::Unknown(v),
        }
    }
}
