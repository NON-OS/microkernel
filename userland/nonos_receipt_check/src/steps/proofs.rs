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
//! Step 4, proofs: no sorry, the extra-axiom count shown beside every seal,
//! and with the Lean sources of the bundle, lean_tree_hash is theirs. Re-running
//! the proofs needs the Lean toolchain the link names; this step never does
//! it, and says so, so a report never claims proofs it did not re-check.

use alloc::vec::Vec;

use nonos_receipt::{Attachments, Proofs};

use crate::hashes::tree_hash;
use crate::report::{Note, Status};
use crate::why::Why;

pub fn proofs(p: &Proofs, a: &Attachments) -> (Status, Vec<Note>) {
    if p.sorry_count != 0 {
        let why = Why::OutOfRange(u64::from(p.sorry_count));
        return (Status::Fail { field: "sorry_count", why }, Vec::new());
    }
    let mut notes = Vec::from([Note::ExtraAxioms(p.extra_axioms)]);
    match &a.proofs {
        Some(files) if tree_hash(files) != Some(p.lean_tree_hash) => {
            return (Status::Fail { field: "lean_tree_hash", why: Why::Differs }, Vec::new());
        }
        Some(_) => {}
        None => notes.push(Note::ProofSourcesNotGiven),
    }
    notes.push(Note::ProofsNotRechecked);
    (Status::Pass, notes)
}
