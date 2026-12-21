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

//! The account a staged call is charged to (ADR 0004, bounds page, the
//! account of a thread group). A process gets one when it is made and its
//! threads share it by `Arc`, so no charge keys on a pid or a tgid that can
//! be handed out again. Its counts change only in a hold of the lock of the
//! books; the lock of the account is taken inside that hold and takes none.

use alloc::sync::Arc;
use core::sync::atomic::{AtomicU64, Ordering};
use spin::Mutex;

use super::super::stage_bounds::{Class, STAGE_RATE};

static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

/// The name of an account, never handed out twice in a boot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Token(u64);

/// What the threads of one process have staged, `Live` and `Dying` together.
pub struct StageAccount {
    token: Token,
    charge: Mutex<Charge>,
}

/// The counts of an account, per class.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Charge {
    pub(crate) entries: [usize; 3],
    pub(crate) frames: [usize; 3],
    /// The second of the last stage of each class, and the stages in it.
    pub(crate) pace: [(u64, u32); 3],
}

impl StageAccount {
    /// A new account reading 0, with a token never handed out before in this
    /// boot; `None` once the 64-bit count of tokens is spent.
    pub fn open() -> Option<Arc<Self>> {
        let token =
            NEXT_TOKEN.fetch_update(Ordering::AcqRel, Ordering::Acquire, |t| t.checked_add(1));
        let token = token.ok()?;
        Some(Arc::new(StageAccount { token: Token(token), charge: Mutex::new(Charge::default()) }))
    }

    pub(crate) fn token(&self) -> Token {
        self.token
    }

    /// The counts now, for the host proofs; the kernel reads none of them.
    #[cfg(test)]
    pub(crate) fn charge(&self) -> Charge {
        *self.charge.lock()
    }

    /// Count one stage of `class` in second `now`: false, nothing counted,
    /// for a stage past `STAGE_RATE` in the same second.
    pub(crate) fn pace(&self, class: Class, now: u64) -> bool {
        let mut c = self.charge.lock();
        let Some(slot) = c.pace.get_mut(class.index()) else { return false };
        match *slot {
            (second, count) if second == now && count >= STAGE_RATE => false,
            (second, count) if second == now => {
                *slot = (second, count.saturating_add(1));
                true
            }
            _ => {
                *slot = (now, 1);
                true
            }
        }
    }

    /// Add one entry of `class`, checked and counted in one hold: false,
    /// nothing counted, when `max` are held already.
    pub(crate) fn add_entry(&self, class: Class, max: usize) -> bool {
        let mut c = self.charge.lock();
        let Some(held) = c.entries.get_mut(class.index()) else { return false };
        let Some(n) = held.checked_add(1).filter(|&n| n <= max) else { return false };
        *held = n;
        true
    }

    /// Add `frames` to `class`, checked and counted in one hold: false,
    /// nothing counted, past `max.0` for the class or `max.1` for every
    /// class together.
    pub(crate) fn add_frames(&self, class: Class, frames: usize, max: (usize, usize)) -> bool {
        let mut c = self.charge.lock();
        let total = c.frames.iter().try_fold(frames, |sum, &f| sum.checked_add(f));
        let Some(staged) = c.frames.get_mut(class.index()) else { return false };
        let new = staged.checked_add(frames).filter(|&n| n <= max.0);
        let (Some(n), Some(_)) = (new, total.filter(|&t| t <= max.1)) else { return false };
        *staged = n;
        true
    }

    /// Give back `entries` and `frames` of `class`, never below 0.
    pub(crate) fn give_back(&self, class: Class, entries: usize, frames: usize) {
        let mut c = self.charge.lock();
        if let Some(e) = c.entries.get_mut(class.index()) {
            *e = e.saturating_sub(entries);
        }
        if let Some(f) = c.frames.get_mut(class.index()) {
            *f = f.saturating_sub(frames);
        }
    }
}
