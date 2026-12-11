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
//! What a proof bundle must carry. A bundle is what lets a stranger run
//! every step with no network (§5), so in a bundle an artifact a link names
//! and the bundle lacks fails that the step of the link, by the name of the attachment.

use alloc::vec::Vec;

use crate::report::{Note, Status};
use crate::why::Why;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// A receipt on its own: what is not given is said, not failed.
    Receipt,
    /// A proof bundle: what is not given fails.
    Bundle,
}

/// The attachment a "not given" note stands for.
fn missing(n: &Note) -> Option<&'static str> {
    Some(match n {
        Note::TestFilesNotGiven => "test_file",
        Note::SourceNotGiven => "source",
        Note::ElfNotGiven => "elf",
        Note::InferencesNotGiven(_) => "inference",
        Note::ProofSourcesNotGiven => "proofs",
        Note::TrailerNotGiven => "trailer",
        _ => return None,
    })
}

pub fn required(step: (Status, Vec<Note>), mode: Mode) -> (Status, Vec<Note>) {
    let (status, notes) = step;
    let absent = notes.iter().find_map(missing);
    match (mode, status, absent) {
        (Mode::Bundle, Status::Pass, Some(field)) => {
            (Status::Fail { field, why: Why::Absent }, notes)
        }
        (_, status, _) => (status, notes),
    }
}
