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

//! A take holds no reference to the account across its pauses (ADR 0004, the
//! teardown page): a thread killed at a pause of the reclaim parks for good
//! and never drops what it holds, so the account is asked for at each admit
//! and dropped with its hold (`flow_take.rs`). At every pause of a take that
//! zeroes its own dying runs, the account is held by the caller, the pause
//! and the entries of the books alone.

use std::sync::Arc;

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::flow::{finish, orphan};
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;

fn staged(h: &mut Host, pid: u32, a: &Arc<StageAccount>, n: usize) {
    let t = take(h, pid, a, (Class::Open, pages(n))).expect("room");
    assert!(pace(h, &t).is_ok());
    claim(h, &t, 1 << 20, 0).expect("a run");
}

#[test]
fn no_reference_to_the_account_lives_across_a_pause_of_the_take() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    staged(&mut h, 5, &a, 33);
    staged(&mut h, 6, &a, 17);
    orphan(&mut h, 5);
    orphan(&mut h, 6);
    let mine = Arc::clone(&a);
    h.at_pause = Some(Box::new(move |b| {
        let held = b.slots.iter().flatten().filter(|e| Arc::ptr_eq(&e.account, &mine)).count();
        assert_eq!(Arc::strong_count(&mine), held + 2, "the take holds the account at a pause");
    }));
    let t = take(&mut h, 7, &a, (Class::Open, pages(16))).expect("room once its runs are freed");
    assert_eq!(h.pauses, 3, "the take paused in its reclaim");
    h.at_pause = None;
    finish(&mut h, t);
}
