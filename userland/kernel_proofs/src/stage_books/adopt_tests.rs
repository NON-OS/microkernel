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

//! A nit of the third review: a run claimed for an entry made `Dying`
//! between the claim and its record is handed to the drain, which zeroes and
//! frees it, never counted lost and kept from the allocator for good.

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::flow::step_dying;
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;

#[test]
fn a_run_claimed_for_an_entry_made_dying_before_its_record_goes_to_the_drain() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Broker, pages(32))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    h.at_claim = Some(Box::new(|b| drop(b.make_dying(1))));
    assert!(claim(&mut h, &t, 1 << 20, 0).is_err(), "the call goes on as refused");
    h.at_claim = None;
    assert_eq!((h.books.lost, h.lines.len()), (0, 0), "counted lost");
    for _ in 0..4 {
        step_dying(&mut h, 0);
    }
    let start = *h.runs.keys().next().expect("the run");
    assert!(h.runs[&start].zeroed.iter().all(|&z| z), "freed unzeroed");
    assert_eq!((h.freed(), h.books.entries(), h.books.lost), (1, 0, 0));
    assert_eq!((a.charge().entries, a.charge().frames, h.promised.get()), ([0; 3], [0; 3], 0));
}
