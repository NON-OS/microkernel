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
//! The sentence a person reads in the Terminal when a program does not
//! start, for the steps that log only a marker. No crate paths here, so host
//! proofs mount this file as it is. The refused proof and the refused
//! arguments name the program themselves (start_guest.rs, app/listed.rs).

use alloc::format;
use alloc::string::String;

/// Markers whose step has already said why, in words, to the Terminal.
const SAID: [&[u8]; 3] = [
    b"[LINUX] unproven program\n",
    b"[LINUX] listed arguments refused\n",
    b"[LINUX] not started in its image\n",
];

/// What each marker means, in a few words.
const WHY: [(&[u8], &str); 9] = [
    (b"[LINUX] its home could not be opened\n", "its home folder could not be made"),
    (b"[LINUX] not an elf\n", "it is not a Linux program"),
    (b"[LINUX] image would not map\n", "there was no room to load it"),
    (b"[LINUX] image would not copy\n", "there was no room to load it"),
    (b"[LINUX] interpreter missing or broken\n", "the loader it names is missing or broken"),
    (
        b"[LINUX] refused: nothing vouches for the interpreter\n",
        "nothing vouches for the loader it names",
    ),
    (b"[LINUX] stack refused\n", "its arguments and environment do not fit"),
    (b"[LINUX] start refused\n", "the system would not start it"),
    (
        b"[LINUX] a terminal program, and no Terminal took it\n",
        "it needs a Terminal, and none took it",
    ),
];

/// The line for a start that ended at `step` (its marker) for the program
/// at `path`, or None when the step has said why already.
pub fn refused(path: &[u8], step: &[u8]) -> Option<String> {
    if SAID.contains(&step) {
        return None;
    }
    let name = String::from_utf8_lossy(path);
    let why = match WHY.iter().find(|(m, _)| *m == step) {
        Some((_, why)) => String::from(*why),
        None => {
            let marker = String::from_utf8_lossy(step);
            let marker = marker.trim();
            format!("it was refused ({})", marker.strip_prefix("[LINUX] ").unwrap_or(marker))
        }
    };
    Some(format!("linux: {name} does not start: {why}\n"))
}
