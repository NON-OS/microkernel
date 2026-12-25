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

//! A name as a line may show it: a file name from a disk, or an operand,
//! printed between the words of a command's line. Every character a
//! terminal would act on or a reader would misread is shown escaped as the
//! editor shows it (`^[`, `^J`, `<U+202E>`), the line end and the tab
//! among them, so one name is one row; a byte that is not UTF-8 is shown
//! as U+FFFD. The name is only shown so: the command acts on its bytes.

use alloc::vec::Vec;

use super::width::{escaped, is_unsafe};

/// `name` as a line shows it.
#[must_use]
pub fn shown(name: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(name.len());
    let mut put = |c: char| {
        let mut buf = [0u8; 10];
        if is_unsafe(c) {
            v.extend_from_slice(escaped(c, &mut buf));
        } else {
            v.extend_from_slice(c.encode_utf8(&mut buf[..4]).as_bytes());
        }
    };
    for chunk in name.utf8_chunks() {
        chunk.valid().chars().for_each(&mut put);
        if !chunk.invalid().is_empty() {
            put('\u{FFFD}');
        }
    }
    v
}

/// The first character of `bytes` as a line shows it: a flag a command
/// does not know, said back as one character.
#[must_use]
pub fn shown_first(bytes: &[u8]) -> Vec<u8> {
    let end = (1..=bytes.len().min(4))
        .find(|&n| core::str::from_utf8(&bytes[..n]).is_ok())
        .unwrap_or(1.min(bytes.len()));
    shown(&bytes[..end])
}
