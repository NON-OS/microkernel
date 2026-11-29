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

//! Colour sums in whole numbers.

/// `c` at `k` of 256 of its brightness.
pub fn scale(c: [u8; 3], k: u16) -> [u8; 3] {
    c.map(|v| (v as u32 * k as u32 / 256).min(255) as u8)
}

/// `c` toward `to` by `k` of 256.
pub fn mix(c: [u8; 3], to: [u8; 3], k: u16) -> [u8; 3] {
    let k = k.min(256) as i32;
    [0, 1, 2].map(|i| (c[i] as i32 + (to[i] as i32 - c[i] as i32) * k / 256) as u8)
}

/// Light added to `c`: `to` at `k` of 256, each channel held at 255.
pub fn add(c: [u8; 3], to: [u8; 3], k: u16) -> [u8; 3] {
    [0, 1, 2].map(|i| (c[i] as u32 + to[i] as u32 * k as u32 / 256).min(255) as u8)
}
