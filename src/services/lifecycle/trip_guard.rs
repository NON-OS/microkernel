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

//! What a trip lock grants (L81b): a read, or the write when `WHOLE`,
//! given back on drop, waking who waits once the lock is free.

use core::ops::{Deref, DerefMut};

use super::trip_lock::TripLock;

pub struct TripGuard<'a, T, const WHOLE: bool> {
    lock: &'a TripLock<T>,
    me: u32,
}

pub type TripRead<'a, T> = TripGuard<'a, T, false>;
pub type TripWrite<'a, T> = TripGuard<'a, T, true>;

impl<T> TripLock<T> {
    pub fn read(&self) -> TripRead<'_, T> {
        TripGuard { lock: self, me: self.wait(false) }
    }

    pub fn write(&self) -> TripWrite<'_, T> {
        TripGuard { lock: self, me: self.wait(true) }
    }

    /// `f` on the data now, as its writer, or None without waiting: when the
    /// rows are held, or anyone is inside. For a path that may not wait at
    /// all, the power-off wipe once the other CPUs have stopped.
    pub fn try_now<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let rows = self.rows.try_lock()?;
        if !rows.free() {
            return None;
        }
        // SAFETY: no one is inside and the rows stay held across `f`, so no
        // guard can be granted until it returns.
        Some(f(unsafe { &mut *self.data.get() }))
    }
}

impl<T> TripLock<T> {
    /// Every byte of the data zeroed, whoever is inside: what is left of a
    /// secret in it goes too. Nothing may read the data again.
    ///
    /// # Safety
    /// No holder or waiter of this lock ever runs again, as once a power-off
    /// has halted every other CPU and masked this one, and the caller never
    /// takes the lock after.
    pub(crate) unsafe fn erase(&self) {
        let data = self.data.get().cast::<u8>();
        for i in 0..core::mem::size_of::<T>() {
            // SAFETY: i lies inside the T the cell owns, and by the contract
            // no one else reaches it now or reads it as a T again.
            unsafe { core::ptr::write_volatile(data.add(i), 0) };
        }
    }
}

impl<T, const WHOLE: bool> Deref for TripGuard<'_, T, WHOLE> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: held, so no writer but this guard's own is inside.
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for TripGuard<'_, T, true> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the write is held, so no one else is inside.
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T, const WHOLE: bool> Drop for TripGuard<'_, T, WHOLE> {
    fn drop(&mut self) {
        if WHOLE {
            self.lock.left(false);
        }
        let (had, woken) = crate::smp::lock_responsive(&self.lock.rows).give(self.me, WHOLE);
        super::trip_back::gave(self.me, had);
        woken.into_iter().for_each(crate::sched::wake_process);
    }
}
