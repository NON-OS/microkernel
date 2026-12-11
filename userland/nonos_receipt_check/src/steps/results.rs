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
//! Step 6, results: run against link 3 ELF for link 1 seals, one
//! outcome per sealed path in path byte order, each once, and the link
//! passes only when every outcome is pass.

use alloc::vec::Vec;

use nonos_receipt::{Attachments, Build, Results, Tests, Verdict};

use crate::report::{Note, Status};
use crate::why::Why;

pub fn results(r: &Results, t: &Tests, b: &Build, a: &Attachments) -> (Status, Vec<Note>) {
    let fail = |field, why| (Status::Fail { field, why }, Vec::new());
    // No step checks an events log against log_id, first_seq and last_seq,
    // so a bundle that carries one is refused, never passed.
    if a.events.is_some() {
        return fail("events", Why::Unbound);
    }
    if r.seal_root != t.seal_root {
        return fail("seal_root", Why::Differs);
    }
    if r.elf_digest != b.elf_digest {
        return fail("elf_digest", Why::Differs);
    }
    if r.outcomes.len() != usize::from(t.seal_count) {
        return fail("count", Why::OutOfRange(r.outcomes.len() as u64));
    }
    let ordered = r.outcomes.windows(2).all(|w| w[0].path.as_bytes() < w[1].path.as_bytes());
    if !ordered {
        return fail("outcomes", Why::Differs);
    }
    let sealed = |p: &str| a.test_files.iter().any(|f| f.path == p);
    if !a.test_files.is_empty() && !r.outcomes.iter().all(|o| sealed(&o.path)) {
        return fail("outcomes", Why::Differs);
    }
    if let Some(i) = r.outcomes.iter().position(|o| o.result != Verdict::Pass) {
        return fail("outcomes", Why::NotPassed(i));
    }
    match r.outcomes.is_empty() {
        true => (Status::Pass, Vec::from([Note::NoTests])),
        false => (Status::Pass, Vec::new()),
    }
}
