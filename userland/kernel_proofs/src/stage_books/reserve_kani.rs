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

//! The rule of reserve_tests.rs for every count: a claim or a promise is
//! admitted only when it leaves `keep` free beyond every promise, and the
//! steps of a promise never wrap.

use super::promise_rule::{admits, after_give_back, after_take};

#[kani::proof]
fn an_admitted_claim_or_promise_leaves_keep_beyond_every_promise() {
    let (free, promised, pages, keep): (usize, usize, usize, usize) =
        (kani::any(), kani::any(), kani::any(), kani::any());
    if admits(free, promised, pages, keep) {
        let after = free - pages;
        assert!(after >= promised + keep);
        assert!(free >= promised + pages + keep);
    }
}

#[kani::proof]
fn the_steps_of_a_promise_never_wrap() {
    let (promised, left): (usize, usize) = (kani::any(), kani::any());
    assert!(after_take(promised).is_none_or(|n| n < promised));
    assert!(after_give_back(promised, left).is_none_or(|n| n <= promised));
}
