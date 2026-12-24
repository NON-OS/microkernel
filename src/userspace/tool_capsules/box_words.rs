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

//! The words `tool.linux.box` starts the box with (capsule_linux_box): the
//! caller's argv must open with `--box` and a box word, as `linux --box`
//! takes them, and the box gets them behind `linux`, the first word every
//! run of the personality reads. Pure, for the host proofs.

use alloc::string::String;
use alloc::vec::Vec;

/// The words the box starts with, or None for an argv that names no box:
/// empty, not text, not opening with `--box`, or with no word after it.
pub(super) fn box_words(raw: &[&[u8]]) -> Option<Vec<String>> {
    if raw.first() != Some(&b"--box".as_slice()) || raw.get(1).is_none_or(|w| w.is_empty()) {
        return None;
    }
    let mut words = Vec::with_capacity(raw.len() + 1);
    words.push(String::from("linux"));
    for w in raw {
        words.push(String::from(core::str::from_utf8(w).ok()?));
    }
    Some(words)
}
