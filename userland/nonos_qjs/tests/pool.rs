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

//! The heap of every page's JavaScript is held to one count: a block is
//! taken only while the count stays under its ceiling, and the C
//! allocator the capsule gives the engines takes and gives each block.
//!
//! Run with `cargo test --release --features hosted`.

use nonos_qjs::pool::{give, held, take, ALL_SCRIPTS};

#[test]
fn blocks_are_taken_up_to_the_ceiling_and_given_back() {
    assert_eq!(held(), 0);
    assert!(take(ALL_SCRIPTS - 10));
    assert!(take(10), "the ceiling itself fits");
    assert_eq!(held(), ALL_SCRIPTS);
    assert!(!take(1), "one byte past it does not");
    assert_eq!(held(), ALL_SCRIPTS, "a refusal counts nothing");
    give(10);
    assert!(!take(11) && take(10));
    give(ALL_SCRIPTS);
    assert_eq!(held(), 0);
    assert!(!take(usize::MAX), "a size that overflows is refused");
    give(1);
    assert_eq!(held(), 0, "giving more than is held stops at nothing");
}

const STUBS: &str = include_str!("../src/alloc_stubs.rs");

#[test]
fn the_capsule_s_allocator_counts_every_block() {
    assert!(STUBS.contains("if size == 0 || !pool::take(size) {"));
    assert!(STUBS.contains("dealloc(base, layout(size + HDR));\n    pool::give(size);"));
    assert!(STUBS.contains("if size > old && !pool::take(size - old) {"));
    assert!(STUBS.contains("pool::give(size.saturating_sub(old));"));
    assert!(STUBS.contains("pool::give(old.saturating_sub(size));"));
    /* A failed allocation gives back what it took. */
    let failed = STUBS.find("if base.is_null() {\n        pool::give(size);");
    assert!(failed.is_some());
}
