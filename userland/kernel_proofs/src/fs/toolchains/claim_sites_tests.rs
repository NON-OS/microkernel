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

//! The claim on the hashes of a bundle as the kernel takes and gives it
//! back, read out of the kernel source: the claimant is the calling thread,
//! a claimant gone is taken over, liveness is asked with the shelf
//! unlocked, a death gives the claim back; and the one place a chunk is
//! checked.

use super::sites_tests::files;
use crate::proofs_8::transport_takeover::text::code;

const CLAIM: &str = include_str!("../../../../../src/fs/toolchains/claim.rs");
const CALL: &str = include_str!("../../../../../src/fs/toolchains/read_call.rs");
const FORGET: &str = include_str!("../../../../../src/process/exit/forget.rs");

fn has(text: &str, want: &str) {
    assert!(code(text).contains(&code(want)), "no `{want}`");
}

#[test]
fn a_claimant_found_dead_is_taken_over_with_the_shelf_unlocked() {
    has(CLAIM, "let seen = shelf.lock().claim_hashes(i, caller, None); match seen {");
    has(
        CLAIM,
        "Look::Reading(p) if PROCESS_TABLE.find_by_pid(p).is_none() => \
         { shelf.lock().claim_hashes(i, caller, Some(p)) }",
    );
    has(CLAIM, "shelf.lock().release_hashes(i, caller); e }");
    has(CALL, "match answer((bundles.len(), pid), (i, placed), &want, n)");
}

#[test]
fn a_death_gives_its_claims_back() {
    has(
        FORGET,
        "crate::fs::toolchains::forget_reader(pid); crate::fs::toolchains::forget_claims(pid);",
    );
    has(CLAIM, "pub(crate) fn forget_claims(pid: u32) { if let Some(shelf) = SHELF.get() { shelf.lock().forget(pid); } }");
    assert_eq!(files("forget_claims("), ["fs/toolchains/claim.rs", "process/exit/forget.rs"]);
}

#[test]
fn a_chunk_is_checked_in_one_place() {
    assert_eq!(files("Checked::of("), ["fs/toolchains/serve.rs"], "a second check site");
}
