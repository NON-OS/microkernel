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
//! Step 3, build: built from the tree of link 2; with the ELF of the bundle, its
//! BLAKE3 is elf_digest; each inference digest is one an attached record
//! hashes to.

use alloc::vec::Vec;

use nonos_receipt::{Attachments, Build, Source};

use crate::hashes::blake3;
use crate::report::{Note, Status};
use crate::why::Why;

pub fn build(b: &Build, s: &Source, a: &Attachments) -> (Status, Vec<Note>) {
    let fail = |field, why| (Status::Fail { field, why }, Vec::new());
    if b.tree_hash != s.tree_hash {
        return fail("tree_hash", Why::Differs);
    }
    let mut notes = Vec::new();
    match &a.elf {
        Some(elf) if blake3(elf) != b.elf_digest => return fail("elf_digest", Why::Differs),
        Some(_) => {}
        None => notes.push(Note::ElfNotGiven),
    }
    // The records attached are the records named, each as often: one the
    // link does not name, or a second copy, would ride along unbound.
    let mut attached: Vec<[u8; 32]> = a.inferences.iter().map(|r| blake3(r)).collect();
    let mut named = b.inferences.clone();
    attached.sort_unstable();
    named.sort_unstable();
    if !a.inferences.is_empty() && attached != named {
        return fail("inferences", Why::Differs);
    }
    if a.inferences.is_empty() && !b.inferences.is_empty() {
        notes.push(Note::InferencesNotGiven(b.inferences.len()));
    }
    (Status::Pass, notes)
}
