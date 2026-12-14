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
//! The crew at the width its search finds (`tune`). A worker learns its
//! seat as it starts, and a round names how many seats take part; the
//! rest sit it out, and while a width is held they sleep on a word of
//! their own, so the wake of a round asks nothing of the host for them.
//! A search wakes them all, since it may want any of them.

use super::crew_state::{Crew, Park};
use super::tune::Tune;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub(super) struct Shape {
    width: AtomicU32,
    seats: AtomicU32,
    held: AtomicBool,
    rest: AtomicU32,
    tune: UnsafeCell<Tune>,
}

impl Shape {
    pub(super) const fn new() -> Self {
        Shape {
            width: AtomicU32::new(u32::MAX),
            seats: AtomicU32::new(0),
            held: AtomicBool::new(false),
            rest: AtomicU32::new(0),
            tune: UnsafeCell::new(Tune::new()),
        }
    }
}

impl<P: Park> Crew<P> {
    /// The workers the rounds now take, of `hands`.
    pub fn width(&self) -> u32 {
        self.shape.width.load(Ordering::Acquire).min(self.hands())
    }

    /// The seat of a worker as it starts: how many started before it.
    pub(super) fn seat(&self) -> u32 {
        self.shape.seats.fetch_add(1, Ordering::Relaxed)
    }

    /// Before a round: its width, and the clock as it begins; 0 where the
    /// host has no clock, and then every worker takes part.
    pub(super) fn shape(&self) -> (u32, u64) {
        let t = self.park.now();
        if t == 0 {
            return (u32::MAX, 0);
        }
        // SAFETY: only the poster, which holds `busy`, reaches the search.
        let tune = unsafe { &mut *self.shape.tune.get() };
        let width = tune.width(self.hands());
        self.shape.width.store(width, Ordering::Release);
        (width, t)
    }

    /// After a round begun at `t`: the search counts it, and when a new
    /// search begins the workers resting outside the width are woken.
    pub(super) fn shaped(&self, t: u64) {
        if t == 0 {
            return;
        }
        // SAFETY: as in `shape`: only the poster, holding `busy`.
        let tune = unsafe { &mut *self.shape.tune.get() };
        let began = tune.took(self.park.now().saturating_sub(t));
        let held = !tune.searching();
        if held && !self.shape.held.load(Ordering::Relaxed) {
            // The search has just ended: the width found, from now on.
            self.shape.width.store(tune.width(self.hands()), Ordering::Release);
        }
        self.shape.held.store(held, Ordering::SeqCst);
        if began {
            self.shape.rest.fetch_add(1, Ordering::SeqCst);
            self.park.wake_all(&self.shape.rest);
        }
    }

    /// Whether the worker in `seat` sits this round out. While a width is
    /// held that leaves it out, it sleeps until a search begins.
    pub(super) fn outside(&self, seat: u32) -> bool {
        loop {
            let rest = self.shape.rest.load(Ordering::SeqCst);
            if seat < self.shape.width.load(Ordering::Acquire) {
                return false;
            }
            if !self.shape.held.load(Ordering::SeqCst) {
                return true;
            }
            self.park.wait(&self.shape.rest, rest);
        }
    }
}
