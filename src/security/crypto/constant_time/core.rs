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

#[inline(always)]
pub fn ct_select_u8(condition: u8, a: u8, b: u8) -> u8 {
    let mask = 0u8.wrapping_sub(condition);
    b ^ (mask & (a ^ b))
}

#[inline(always)]
pub fn ct_select_u32(condition: u32, a: u32, b: u32) -> u32 {
    let mask = 0u32.wrapping_sub(condition);
    b ^ (mask & (a ^ b))
}

#[inline(always)]
pub fn ct_select_u64(condition: u64, a: u64, b: u64) -> u64 {
    let mask = 0u64.wrapping_sub(condition);
    b ^ (mask & (a ^ b))
}
