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

//! The directory waiting for the chosen route (route_wait_rule.rs): what the
//! connects of a sweep met, whether it waits, and the route read while it
//! does. The capsule's manager runs on one thread; the atomics only keep
//! this out of the manager's state, which every other stage shares.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::route_wait_rule::{turn, waits, Turn};
use crate::route_now::carried;
use crate::trace;

static REFUSED: AtomicBool = AtomicBool::new(false);
static ACCEPTED: AtomicBool = AtomicBool::new(false);
static WAITING: AtomicBool = AtomicBool::new(false);
static READ_AT: AtomicU64 = AtomicU64::new(0);

/// A connect of this sweep net.tcp refused for the route.
pub fn refused() {
    REFUSED.store(true, Ordering::Relaxed);
}

/// A connect of this sweep net.tcp accepted.
pub fn accepted() {
    ACCEPTED.store(true, Ordering::Relaxed);
}

/// After a sweep that left `held` certificates: whether it now waits for
/// the route, said once as it begins. The sweep's marks start over.
pub fn after_sweep(held: usize, now: u64) -> bool {
    let refused = REFUSED.swap(false, Ordering::Relaxed);
    let accepted = ACCEPTED.swap(false, Ordering::Relaxed);
    if !waits(held, refused, accepted) {
        return false;
    }
    if !WAITING.swap(true, Ordering::Relaxed) {
        trace::say(b"the chosen route is not Tor: the directory waits until it is");
    }
    READ_AT.store(now, Ordering::Relaxed);
    true
}

/// Whether the directory holds this turn: true while it waits and the route
/// does not carry net.anon; false once it does, said once, and when it was
/// not waiting.
pub fn holding(now: u64) -> bool {
    let waiting = WAITING.load(Ordering::Relaxed);
    match turn(waiting, READ_AT.load(Ordering::Relaxed), now, carried) {
        Turn::Go => false,
        Turn::Hold => true,
        Turn::StillHeld => {
            READ_AT.store(now, Ordering::Relaxed);
            true
        }
        Turn::Wake => {
            WAITING.store(false, Ordering::Relaxed);
            trace::say(b"the chosen route carries net.anon again: asking the directory");
            false
        }
    }
}
