// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What the boot log says about the floor approvals and PCR 4 of this boot.
//! PCR 4 names the loader and the boot path of the machine, so the value is
//! said only where someone has to approve it: by a loader that ships no
//! approvals yet, which is how a release measures its platforms, and on a
//! development image. Pure.

extern crate alloc;

use alloc::string::String;

use super::approvals::Approvals;

pub struct Pcr4Note {
    pub covered: bool,
    pub line: String,
}

pub fn pcr4_note(approvals: &Approvals, pcr4: &[u8; 32]) -> Pcr4Note {
    let covered = approvals.cover(pcr4);
    let mut line = String::new();
    if approvals.empty() || approvals.dev() {
        line.push_str("floor PCR 4 ");
        for b in pcr4 {
            line.push_str(&alloc::format!("{b:02x}"));
        }
        line.push_str("; ");
    }
    line.push_str(if covered {
        "floor approvals: this boot path is covered"
    } else {
        "floor approvals: none for this boot path; the floor is held, not raised"
    });
    Pcr4Note { covered, line }
}
