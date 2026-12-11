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

//! Little-endian fields at fixed places. Every read is bounds-checked: bytes
//! from a drive that end early are refused as Error::Length, never indexed
//! past their end.

use crate::error::Error;

fn at<const N: usize>(b: &[u8], at: usize) -> Result<[u8; N], Error> {
    let end = at.checked_add(N).ok_or(Error::Length)?;
    b.get(at..end).and_then(|s| s.try_into().ok()).ok_or(Error::Length)
}

pub fn u16_at(b: &[u8], i: usize) -> Result<u16, Error> {
    at(b, i).map(u16::from_le_bytes)
}

pub fn u32_at(b: &[u8], i: usize) -> Result<u32, Error> {
    at(b, i).map(u32::from_le_bytes)
}

pub fn u64_at(b: &[u8], i: usize) -> Result<u64, Error> {
    at(b, i).map(u64::from_le_bytes)
}

pub fn d32_at(b: &[u8], i: usize) -> Result<[u8; 32], Error> {
    at(b, i)
}
