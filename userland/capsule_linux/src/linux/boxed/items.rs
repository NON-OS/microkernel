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

//! The items of an `allow:` box, split into its folders, its destinations
//! and, named by `mem:<MiB>`, its memory ceiling (memory.rs).

use alloc::vec::Vec;

use super::folders::folder;
use super::memory::MOST_MIB;

/// The folders, the destinations, and the memory ceiling in bytes if one
/// is named.
pub type Items = (Vec<Vec<u8>>, Vec<u8>, Option<u64>);

pub fn allowed(items: &[u8]) -> Result<Items, &'static str> {
    let (mut folders, mut nets, mut memory) = (Vec::new(), Vec::new(), None);
    for item in items.split(|b| *b == b',') {
        if let Some(dest) = item.strip_prefix(b"net:") {
            nets.push(dest);
        } else if let Some(mib) = item.strip_prefix(b"mem:") {
            if memory.replace(mebibytes(mib)? << 20).is_some() {
                return Err("mem: named twice");
            }
        } else {
            folders.push(folder(item)?);
        }
    }
    folders.sort();
    folders.dedup();
    Ok((folders, super::dests::list(&nets)?, memory))
}

/// `<MiB>` as plain decimal digits, from 1 to MOST_MIB.
fn mebibytes(word: &[u8]) -> Result<u64, &'static str> {
    if word.is_empty() || word.len() > 4 || !word.iter().all(u8::is_ascii_digit) {
        return Err("mem: takes a number of MiB");
    }
    let n = word.iter().fold(0u64, |n, d| n * 10 + u64::from(d - b'0'));
    match n {
        1..=MOST_MIB => Ok(n),
        _ => Err("mem: is past the memory a box may hold"),
    }
}
