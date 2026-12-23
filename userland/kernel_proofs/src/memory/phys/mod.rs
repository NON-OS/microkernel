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

/* Mirrors the kernel `crate::memory::phys` parent for the included span walk,
 * and for the tests, its allocator steps, bitmap, errors, quarantine and types;
 * the stage books (stage_books/) free their runs through the same steps. */
#[cfg(test)]
mod alloc_host;
#[cfg(test)]
pub(crate) mod alloc_support;
#[cfg(test)]
pub(crate) mod allocator;
#[cfg(test)]
#[path = "../../../../../src/memory/phys/bitmap/mod.rs"]
mod bitmap;
#[cfg(test)]
mod counter_tests;
#[cfg(test)]
#[path = "../../../../../src/memory/phys/error/mod.rs"]
pub mod error;
#[cfg(test)]
mod keeping_hold_tests;
#[cfg(test)]
mod keeping_move_tests;
#[cfg(test)]
mod keeping_promised_tests;
#[cfg(test)]
mod keeping_tests;
#[cfg(test)]
mod phys_bitmap_scans_tests;
#[cfg(test)]
mod phys_word_scan_tests;
#[cfg(test)]
mod promise_glue_tests;
#[cfg(test)]
mod promised_tests;
#[cfg(test)]
pub(crate) mod quarantine;
#[cfg(test)]
mod reported_keep_tests;
#[cfg(test)]
mod reported_match_tests;
#[cfg(test)]
mod reported_tests;
#[cfg(test)]
pub mod types;

#[path = "../../../../../src/memory/phys/constants/mod.rs"]
pub mod constants;

#[path = "../../../../../src/memory/phys/usable_span.rs"]
pub mod usable_span;

/// The kernel's walk of the usable stretches of a span, for the proofs: the
/// gaps it hands to `gap` and the bytes of whole frames the regions cover.
pub fn walk_usable(sorted: &[(u64, u64)], start: u64, end: u64, gap: impl FnMut(u64, u64)) -> u64 {
    usable_span::walk_usable(sorted, start, end, gap)
}

#[cfg(test)]
mod staged_run_tests;
#[cfg(test)]
mod wipe_held_tests;
// The rule of a promise for every count, where Kani builds (lib.rs
// mounts the test groups of stage_books/ for tests alone).
#[cfg(kani)]
#[path = "../../../../../src/memory/phys/allocator/promise_rule.rs"]
mod promise_rule;
#[cfg(kani)]
#[path = "../../stage_books/reserve_kani.rs"]
mod reserve_kani;
