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

//! What the serve loop tells the armed box of the pages its family takes and
//! gives back. Without a box, or in one without a ceiling, every take is let
//! through.

use super::state::BOX;

/// `bytes` more pages for the family: false past the armed box's ceiling.
/// The first refusal of a run is said in the log, with the line it met.
pub fn take_pages(bytes: u64) -> bool {
    let mut armed = BOX.0.borrow_mut();
    let Some(a) = armed.as_mut() else { return true };
    if a.memory.take(bytes) {
        return true;
    }
    let example = alloc::format!(
        "{} MiB past {} MiB",
        bytes.div_ceil(1 << 20),
        a.memory.ceiling.unwrap_or(0) >> 20
    );
    a.tally.note(super::kind::Kind::Memory, example.as_bytes());
    if a.memory.refused == 1 {
        let line = alloc::format!(
            "[LINUX] box memory: {} MiB held, {} MiB more refused, ceiling {} MiB\n",
            a.memory.pages >> 20,
            bytes.div_ceil(1 << 20),
            a.memory.ceiling.unwrap_or(0) >> 20
        );
        let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    }
    false
}

/// `bytes` pages the family gave back.
pub fn give_pages(bytes: u64) {
    if let Some(a) = BOX.0.borrow_mut().as_mut() {
        a.memory.give(bytes);
    }
}
