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

//! A Pay made up past the oldest waiting payments the anchor asks
//! (pool_anchor QUEUED): alone it shows as pending and the anchor passes;
//! held to a second host, its page is refused.

use shield_pool_wallet::Stop;

use super::super::pool_agree::SPLIT;
use super::super::pool_anchor::{held, QUEUED};
use super::super::pool_world_test::make::Two;
use super::super::pool_world_test::{open, Entry, World, ALICE, BOB, PAY};
use super::{eth, sync};

/// A Pay past the oldest QUEUED waiting ones, which the anchor asks.
#[test]
fn a_payment_made_up_past_the_queue_asked_is_refused_at_the_second_host() {
    let mut w = World::default();
    w.pays(10, &open(BOB), 1);
    let filler = w.logs[0].data.clone();
    for _ in 0..QUEUED {
        w.logs.push(Entry { block: 10, topic: PAY, index: 0, data: filler.clone() });
    }
    w.logs.iter_mut().enumerate().for_each(|(i, e)| e.index = i as u64);
    let fake = w.logs.len() - 1;
    w.settled();
    let mut hostile = w.clone();
    let mut paid = World::default();
    paid.pays(10, &open(ALICE), 9);
    hostile.logs[fake].data = paid.logs[0].data.clone();
    let (s, read) = sync(&mut hostile.clone(), ALICE);
    assert_eq!((read, eth(&s)), (Ok(QUEUED as u64 + 1), (0, 9)), "alone, it shows");
    assert_eq!(held(&mut hostile, &s), Ok(()));
    assert!(!hostile.asked.contains(&(fake as u64)), "the anchor never asks it");
    let mut two = Two { hostile, honest: w, at: 0 };
    let (s, read) = sync(&mut two, ALICE);
    assert_eq!((read, eth(&s)), (Err(Stop::Chain(String::from(SPLIT))), (0, 0)));
}
