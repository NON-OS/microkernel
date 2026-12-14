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

//! The bounds themselves, not only that the code keeps to them: the kernel
//! memory one MkMprotect call takes for its view (protect_chunks.rs) and
//! how long a caller tries for a slot of the space lock (space_claims.rs).

use super::super::consts::{MAX_MMAP_SIZE, PAGE_SIZE};
use super::super::protect_chunks::CHUNK_PAGES;
use super::super::space_claims::CLAIM_TRIES;

/// Bytes of view per page read (protect_view.rs): the leaf word, the
/// present frame and at most one held frame, a u64 each, in vectors that
/// grow by doubling, so to the power of two at or above the count.
const VIEW_BYTES_PER_PAGE: u64 = 3 * 8;

#[test]
fn a_view_is_bounded_well_under_a_whole_mapping() {
    assert!(CHUNK_PAGES.is_power_of_two(), "a full chunk grows no vector past it");
    assert!(CHUNK_PAGES * VIEW_BYTES_PER_PAGE <= 128 * 1024, "{CHUNK_PAGES} pages");
    let whole = (MAX_MMAP_SIZE / PAGE_SIZE) as u64;
    assert!(CHUNK_PAGES * 64 <= whole, "a MAX_MMAP_SIZE range takes many chunks");
}

#[test]
fn a_claim_gives_up_within_about_a_million_tries() {
    // Each try takes the pending interrupts and answers shootdowns, a few
    // microseconds at most: a million is seconds, past any honest wait for
    // a slot (one per CPU is free), and short of a hang.
    assert!((1 << 16..=1 << 20).contains(&CLAIM_TRIES), "{CLAIM_TRIES}");
}
