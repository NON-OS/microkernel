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

//! The compositor's pid as the router sends the pointer to it
//! (clients/compositor/pid_cache.rs): a compositor that restarted is found
//! again after the first move that fails, and the pid is asked again now
//! and then even while every move goes through.

use std::cell::Cell;

use crate::pid_cache::{PidCache, ASK_EVERY};

#[test]
fn a_compositor_that_restarted_is_found_after_the_first_failed_move() {
    let cache = PidCache::new();
    let now = Cell::new(40);
    assert_eq!(cache.pid(|| Some(now.get())), Some(40));
    cache.sent(true);
    now.set(41); // the compositor restarted under a new pid
    assert_eq!(cache.pid(|| Some(now.get())), Some(40), "kept while moves go through");
    cache.sent(false);
    assert_eq!(cache.pid(|| Some(now.get())), Some(41), "the dead pid was kept");
}

#[test]
fn the_pid_is_asked_again_every_so_many_moves() {
    let cache = PidCache::new();
    let asked = Cell::new(0);
    for _ in 0..ASK_EVERY * 3 {
        let pid = cache.pid(|| {
            asked.set(asked.get() + 1);
            Some(7)
        });
        assert_eq!(pid, Some(7));
        cache.sent(true);
    }
    assert_eq!(asked.get(), 4, "once at first, then every {ASK_EVERY} moves");
}

#[test]
fn no_compositor_running_is_no_pid() {
    let cache = PidCache::new();
    assert_eq!(cache.pid(|| None), None);
    assert_eq!(cache.pid(|| Some(9)), Some(9));
}
