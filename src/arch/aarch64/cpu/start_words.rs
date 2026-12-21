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

//! The words of the kernel in the start header of a native program (nonos-start/1,
//! which crt1 reads into musl auxv): `hwcap=<hex>` and `hwcap2=<hex>`,
//! lowercase hex with no prefix, put right after the magic word of the header.
//! The hwcap of a parent or hwcap2 word is dropped, so the words a program
//! reads are the kernel, never the claim of its parent. An argv without the
//! header is left as it is, and so is one whose header has no end word,
//! which no start reaches: every route refuses it first
//! (process/core/start_header.rs). Pure over the words and the two values.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

pub const MAGIC: &str = "\u{1}nonos-start/1";
/// The word that ends the header; the argv of the program follows it.
pub const END: &str = "\u{1}";

pub fn put(words: &mut Vec<String>, (hwcap, hwcap2): (u64, u64)) {
    if words.first().map(String::as_str) != Some(MAGIC) {
        return;
    }
    let Some(mut header_end) = words.iter().position(|w| w == END) else {
        return;
    };
    let mut at = 1;
    while at < header_end {
        if words[at].starts_with("hwcap=") || words[at].starts_with("hwcap2=") {
            words.remove(at);
            header_end -= 1;
        } else {
            at += 1;
        }
    }
    words.insert(1, format!("hwcap2={hwcap2:x}"));
    words.insert(1, format!("hwcap={hwcap:x}"));
}
