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

//! A keeping claim (allocator/keeping.rs) keeps its reserve beyond every
//! frame promised to a load and not yet taken (allocator/promised.rs):
//! frames free but promised are not there to claim.

use super::alloc_support::{Host, Map};
use super::allocator::claim_keeping;

#[test]
fn a_claim_counts_every_promise_outstanding_in_the_hold_that_claims() {
    for promised in 0..=6usize {
        for pages in 1..=6usize {
            for keep in 0..=3usize {
                let mut m = Map::new(10);
                m.promised = promised;
                let got = claim_keeping(&mut Host::new(&mut m), pages, 0, keep);
                let fits = promised + pages + keep <= 10;
                assert_eq!(got.is_ok(), fits, "{promised} promised, {pages} pages, {keep} kept");
                if !fits {
                    assert_eq!(m.recount(), 10, "nothing set on a refusal");
                }
            }
        }
    }
}
