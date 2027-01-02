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

//! The pool's guard, read as the kernel files stand: once the pool's
//! tables run, a new block is read-only in the direct map, flushed on
//! every CPU, before the book has it, and a block that cannot be guarded
//! is given back with no table given; a refused block is writable again
//! before it is freed; the takeover guards every block in the copy before
//! it loads it, and only then guards each new one.

const POOL: &str = include_str!("../../../../../src/memory/paging/table_pool.rs");
const TAKE: &str = include_str!("../../../../../src/memory/paging/table_takeover.rs");

fn flat(s: &str) -> String {
    let code = s.lines().filter(|l| !l.trim_start().starts_with("//"));
    code.collect::<String>().chars().filter(|c| !c.is_whitespace()).collect()
}

fn body<'a>(text: &'a str, f: &str) -> &'a str {
    let at = text.find(&format!("fn{f}(")).unwrap_or_else(|| panic!("{f}"));
    let end = text[at + 1..].find("\nfn").map_or(text.len(), |e| at + 1 + e);
    &text[at..end]
}

/// Each step found after the one before it.
fn order(text: &str, steps: &[&str]) {
    let mut from = 0;
    for s in steps {
        from += text[from..].find(s).unwrap_or_else(|| panic!("{s} after {from} in {text}"));
    }
}

#[test]
fn a_new_block_is_guarded_and_flushed_before_the_book_has_it() {
    let pool = flat(POOL);
    assert!(pool.contains("take_or_grow(||BOOK.lock(),grow,release)"));
    let grow = body(&pool, "grow");
    order(
        grow,
        &[
            "ifGUARDED.load(Ordering::Acquire){",
            "if!guard(crate::arch::paging::read_root(),base,true){",
            "free_contiguous(base,512);returnNone;}",
            "flush(base);",
            "Some(base)",
        ],
    );
}

#[test]
fn a_refused_block_is_writable_again_before_it_is_freed() {
    let pool = flat(POOL);
    let release = body(&pool, "release");
    order(
        release,
        &[
            "if!guard(crate::arch::paging::read_root(),base,false){return;}",
            "flush(base);",
            "free_contiguous(base,512)",
        ],
    );
    assert!(body(&pool, "flush").contains("flush_tlb_one_smp("), "every CPU");
}

#[test]
fn the_takeover_guards_the_copy_before_it_loads_it() {
    let take = flat(TAKE);
    order(
        &take,
        &[
            "if!super::table_pool::guard_all(c.root){",
            "c.fresh.into_iter().for_each(|f|super::table_frames::give(",
            "returnNone;}",
            "adopt_root(c.root)",
            "super::table_pool::start_guarding();",
            "for&fin&c.old{",
        ],
    );
}
