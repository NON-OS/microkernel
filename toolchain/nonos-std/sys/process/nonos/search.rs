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

//! A bare program name found as a Unix shell finds it: each directory of
//! PATH in order, the first that holds the program by that name. An empty
//! entry, which POSIX reads as the working directory, is passed over, so a
//! program is never taken from wherever the caller happens to stand. Pure,
//! so the host proofs hold it (userland/std_pal_proofs).

/// The store path of the program without `.elf`, from the first PATH directory
/// where `is_file` finds `name` or `name.elf`; None for a name that holds a
/// `/`, an empty name, or one no directory holds.
pub(crate) fn search(
    name: &[u8],
    path: &[u8],
    mut is_file: impl FnMut(&[u8]) -> bool,
) -> Option<Vec<u8>> {
    if name.is_empty() || name.contains(&b'/') || name.contains(&0) {
        return None;
    }
    for dir in path.split(|b| *b == b':').filter(|d| !d.is_empty()) {
        let mut at = dir.to_vec();
        if !at.ends_with(b"/") {
            at.push(b'/');
        }
        at.extend_from_slice(name);
        let mut elf = at.clone();
        elf.extend_from_slice(b".elf");
        if is_file(&at) || is_file(&elf) {
            return Some(at);
        }
    }
    None
}
