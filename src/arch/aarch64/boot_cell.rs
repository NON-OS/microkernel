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

//! What boot may share before the MMU is on. With SCTLR_EL1.M clear every
//! access is Device memory, and an Apple core refuses an atomic
//! read-modify-write there (a data abort, DFSC 0x35), which QEMU allows.
//! Until translation is on only the boot CPU runs, so there a load and a
//! store do what the swap would; once it is on, the atomic is taken as
//! before. `BootOnce` is `spin::Once` on those terms, for the values the
//! tree parse and the early windows publish.

use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering};

/// Whether stage 1 translation is on for this CPU: always on a host, where
/// the proofs run this file as a user program (on an aarch64 host too, which
/// traps a read of SCTLR_EL1 at EL0).
pub fn translated() -> bool {
    #[cfg(all(target_arch = "aarch64", target_os = "none"))]
    {
        let sctlr: u64;
        // SAFETY: reading SCTLR_EL1 at EL1 has no effect.
        unsafe {
            core::arch::asm!("mrs {}, sctlr_el1", out(reg) sctlr, options(nomem, nostack, preserves_flags))
        };
        sctlr & 1 != 0
    }
    #[cfg(not(all(target_arch = "aarch64", target_os = "none")))]
    true
}

const EMPTY: u8 = 0;
const RUNNING: u8 = 1;
const DONE: u8 = 2;

/// A value written once and read after, as `spin::Once` keeps one.
pub struct BootOnce<T> {
    state: AtomicU8,
    value: UnsafeCell<MaybeUninit<T>>,
}

// SAFETY: the value is written once, before DONE is stored with Release,
// and read only after DONE is loaded with Acquire.
unsafe impl<T: Send + Sync> Sync for BootOnce<T> {}

impl<T> BootOnce<T> {
    pub const fn new() -> Self {
        Self { state: AtomicU8::new(EMPTY), value: UnsafeCell::new(MaybeUninit::uninit()) }
    }

    /// The value, set by `f` the first time; later calls return it.
    pub fn call_once(&self, f: impl FnOnce() -> T) -> &T {
        if !translated() {
            // The boot CPU alone: a plain test and store.
            if self.state.load(Ordering::Acquire) == EMPTY {
                self.state.store(RUNNING, Ordering::Relaxed);
                self.put(f());
            }
        } else if self
            .state
            .compare_exchange(EMPTY, RUNNING, Ordering::Acquire, Ordering::Acquire)
            .is_ok()
        {
            self.put(f());
        } else {
            while self.state.load(Ordering::Acquire) != DONE {
                core::hint::spin_loop();
            }
        }
        // SAFETY: DONE is stored only after the value is written.
        unsafe { (*self.value.get()).assume_init_ref() }
    }

    pub fn get(&self) -> Option<&T> {
        // SAFETY: DONE, loaded with Acquire, is stored only after the value
        // is written, and nothing writes it again.
        (self.state.load(Ordering::Acquire) == DONE)
            .then(|| unsafe { (*self.value.get()).assume_init_ref() })
    }

    fn put(&self, value: T) {
        // SAFETY: RUNNING was taken by this caller alone, so nothing else
        // writes the value, and nothing reads it before DONE.
        unsafe { (*self.value.get()).write(value) };
        self.state.store(DONE, Ordering::Release);
    }
}

/// `AtomicUsize::fetch_add`, a load and a store before translation.
pub fn fetch_add(a: &AtomicUsize, v: usize) -> usize {
    if translated() {
        return a.fetch_add(v, Ordering::Relaxed);
    }
    let now = a.load(Ordering::Relaxed);
    a.store(now.wrapping_add(v), Ordering::Relaxed);
    now
}

macro_rules! fetch_update {
    ($name:ident, $atomic:ty, $int:ty) => {
        /// `fetch_update` (AcqRel, Acquire), as `fetch_add` is taken.
        pub fn $name(a: &$atomic, mut f: impl FnMut($int) -> Option<$int>) -> Result<$int, $int> {
            if translated() {
                return a.fetch_update(Ordering::AcqRel, Ordering::Acquire, f);
            }
            let now = a.load(Ordering::Acquire);
            a.store(f(now).ok_or(now)?, Ordering::Release);
            Ok(now)
        }
    };
}
fetch_update!(fetch_update_u32, AtomicU32, u32);
fetch_update!(fetch_update_u64, AtomicU64, u64);
