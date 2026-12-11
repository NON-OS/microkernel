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
//! Step 1, tests: the seal count and root are present, a person program
//! carries no task graph or prompt, and with the bundle test files the
//! seal root is theirs.

use alloc::vec::Vec;

use nonos_receipt::{Attachments, Origin, Tests, MAX_SEALS};

use crate::hashes::seal_root;
use crate::report::{Note, Status};
use crate::why::Why;

fn fail(field: &'static str, why: Why) -> (Status, Vec<Note>) {
    (Status::Fail { field, why }, Vec::new())
}

pub fn tests(t: &Tests, a: &Attachments) -> (Status, Vec<Note>) {
    let count = usize::from(t.seal_count);
    if count > MAX_SEALS {
        return fail("seal_count", Why::OutOfRange(count as u64));
    }
    if count > 0 && t.seal_root == [0; 32] {
        return fail("seal_root", Why::Absent);
    }
    if t.origin == Origin::Person && t.graph_hash != [0; 32] {
        return fail("graph_hash", Why::Differs);
    }
    if t.origin == Origin::Person && t.prompt_hash != [0; 32] {
        return fail("prompt_hash", Why::Differs);
    }
    let mut notes = Vec::new();
    if count == 0 {
        notes.push(Note::NoTests);
    }
    if a.test_files.is_empty() {
        if count > 0 {
            notes.push(Note::TestFilesNotGiven);
        }
        return (Status::Pass, notes);
    }
    if a.test_files.len() != count {
        return fail("seal_count", Why::OutOfRange(a.test_files.len() as u64));
    }
    match seal_root(&a.test_files) == Some(t.seal_root) {
        true => (Status::Pass, notes),
        false => fail("seal_root", Why::Differs),
    }
}
