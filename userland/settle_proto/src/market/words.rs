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

//! The word readers every market decoder shares: the data of a log is whole
//! 32-byte words, and the word of a narrow field carries no high bytes.

/// Whether `data` is exactly `n` words.
pub(crate) fn words(data: &[u8], n: usize) -> bool {
    n.checked_mul(32) == Some(data.len())
}

/// Data word `i`, exactly 32 bytes.
pub(crate) fn word(data: &[u8], i: usize) -> Option<&[u8]> {
    data.get(i.checked_mul(32)?..i.checked_add(1)?.checked_mul(32)?)
}

/// A word holding at most `bytes` bytes of value, the rest zero.
pub(crate) fn uint(w: &[u8], bytes: usize) -> Option<u128> {
    crate::opened_log::num(w, bytes)
}

pub(crate) fn u8_of(w: &[u8]) -> Option<u8> {
    uint(w, 1)?.try_into().ok()
}

pub(crate) fn u64_of(w: &[u8]) -> Option<u64> {
    uint(w, 8)?.try_into().ok()
}

pub(crate) fn flag(w: &[u8]) -> Option<bool> {
    match uint(w, 1)? {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

pub(crate) fn addr(w: &[u8]) -> Option<[u8; 20]> {
    crate::opened_log::addr(w)
}

pub(crate) fn bytes32(w: &[u8]) -> Option<[u8; 32]> {
    w.try_into().ok()
}
