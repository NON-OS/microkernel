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

//! What each root port showed when it was last asked, and when it may be
//! asked again. A port whose device failed is asked again at once a few
//! times, then after a wait that doubles; one whose device had no medium
//! waits from the first, so an empty card reader is not reset every few
//! seconds. A port no longer listed is forgotten, so a device plugged into
//! it anew is asked at once. A device that failed because driver.xhci0 did
//! not answer is the controller's failure, not its own: it is asked again
//! at once, then after 1, 2 and 4 s (`host_failed`), and none of that counts
//! toward the wait a failing device takes, which past the block layer's
//! 15 s and the disk probe's minute would have lost the boot disk to a slow
//! controller.

use crate::clock::Deadline;
use crate::xhci::Port;

/// Failures in a row a port is asked again at once for.
pub(super) const TRIES: u8 = 3;
/// The first wait after them, doubled each time up to 80 seconds.
const FIRST_MS: u64 = 5_000;
const DOUBLINGS: u8 = 4;
/// Failures in a row after which a device still on its port is given up
/// for good, until it leaves the port: the quick tries, then a wait of each
/// length, then the longest a few more times, some five minutes in all. A
/// start that was slow is asked again, each time after a port reset (the
/// address of a bind resets it); a device that never answers stops being
/// reset every 80 seconds. Binds the host did not answer are not added here.
pub(super) const MOST_TRIES: u8 = TRIES + DOUBLINGS + 3;

/// Whether a port with `tries` failures in a row is given up for good.
pub(super) const fn given_up(tries: u8) -> bool {
    tries >= MOST_TRIES
}
/// The waits before each ask after a failure of the host's: at once, then
/// 1, 2 and 4 s. Past them, a host that still does not answer counts as a
/// failure of the device's.
pub const HOST_WAITS_MS: [u64; 4] = [0, 1_000, 2_000, 4_000];

#[derive(Clone, Copy)]
pub(super) enum Seen {
    New,
    /// Another class's device, or not the one served: not asked while it stays.
    NotOurs,
    /// Failed, or had no medium, `tries` times in a row, and asked again
    /// `host` times after failures of the host's.
    Later {
        tries: u8,
        host: u8,
        next: Deadline,
    },
}

pub struct Ports(pub(super) [Seen; 256]);

impl Ports {
    pub fn new() -> Self {
        Self([Seen::New; 256])
    }

    /// Forget every port `listed` does not have.
    pub fn forget_gone(&mut self, listed: &[Port]) {
        for (id, seen) in self.0.iter_mut().enumerate() {
            if !listed.iter().any(|p| usize::from(p.id) == id) {
                *seen = Seen::New;
            }
        }
    }

    /// A device of another class, or (`not_ours` false) one to ask afresh.
    pub fn set(&mut self, id: u8, not_ours: bool) {
        self.0[usize::from(id)] = if not_ours { Seen::NotOurs } else { Seen::New };
    }

    /// A device that failed, or had no medium (`empty`), and waits from the
    /// first time.
    pub fn failed(&mut self, id: u8, empty: bool) {
        let seen = &mut self.0[usize::from(id)];
        let (before, host) =
            if let Seen::Later { tries, host, .. } = *seen { (tries, host) } else { (0, 0) };
        let tries = if empty { before.max(TRIES - 1) } else { before }.saturating_add(1);
        let wait = tries.checked_sub(TRIES).map_or(0, |over| FIRST_MS << over.min(DOUBLINGS));
        *seen = Seen::Later { tries, host, next: Deadline::after_ms(wait) };
    }

    /// A device that failed because the host did not answer: asked again
    /// after the next of `HOST_WAITS_MS`, its count of failures left as it
    /// was; past the last, a failure as `failed` counts it.
    pub fn host_failed(&mut self, id: u8) {
        let seen = &mut self.0[usize::from(id)];
        let (tries, host) =
            if let Seen::Later { tries, host, .. } = *seen { (tries, host) } else { (0, 0) };
        match HOST_WAITS_MS.get(usize::from(host)) {
            Some(&wait) => {
                *seen = Seen::Later { tries, host: host + 1, next: Deadline::after_ms(wait) }
            }
            None => self.failed(id, false),
        }
    }

    /// A device served again: its next failure of the host's is asked
    /// again at once, as the first was; its count of failures stays.
    pub fn served(&mut self, id: u8) {
        if let Seen::Later { host, .. } = &mut self.0[usize::from(id)] {
            *host = 0;
        }
    }

    /// `failed`, or `host_failed` when the last call to the host went
    /// unanswered.
    pub fn failed_by(&mut self, id: u8, empty: bool, host_silent: bool) {
        if host_silent && !empty {
            self.host_failed(id);
        } else {
            self.failed(id, empty);
        }
    }
}
