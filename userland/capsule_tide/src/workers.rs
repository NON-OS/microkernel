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
//! The crew on NONOS: one worker thread per processor beyond the first,
//! each on its own guarded stack (libc `WorkerSeat`), sleeping on the
//! the futex of kernel between jobs. The workers only compute: they make no IPC
//! call, so no service ever sees the id of a worker in place of those of the engine.

use core::sync::atomic::AtomicU32;
use nonos_libc::{syscall_raw, WorkerSeat};
use tide_engine::pool::{Crew, Park, Pool};

/// The syscall tag of the kernel, as the numbers table of libc builds it.
const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const FUTEX_WAIT: i64 = tag4(b"MFTW");
const FUTEX_WAKE: i64 = tag4(b"MFTK");

/// The most workers: sixteen processors' worth.
const MOST: usize = 15;

#[derive(Clone, Copy)]
pub struct Futex;

impl Park for Futex {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        // Untimed: the kernel caps the sleep at its safety bound, and the
        // crew looks at the word again on return.
        // SAFETY: the kernel only reads the u32 at `word`, an AtomicU32 borrowed for the call; it
        // never writes it.
        unsafe { syscall_raw(FUTEX_WAIT, [word.as_ptr() as u64, u64::from(expected), 0, 0, 0, 0]) };
    }

    fn wake_all(&self, word: &AtomicU32) {
        // SAFETY: the kernel takes `word` address only to find its waiters; it neither reads nor
        // writes the u32.
        unsafe { syscall_raw(FUTEX_WAKE, [word.as_ptr() as u64, u64::from(u32::MAX), 0, 0, 0, 0]) };
    }

    #[cfg(target_arch = "x86_64")]
    fn now(&self) -> u64 {
        // SAFETY: RDTSC only reads the time-stamp counter, and the kernel
        // never sets CR4.TSD, so it does not fault in user mode.
        unsafe { core::arch::x86_64::_rdtsc() }
    }
}

static CREW: Crew<Futex> = Crew::new(Futex);
static SEATS: [WorkerSeat; MOST] = [const { WorkerSeat::new() }; MOST];

fn hand(_: usize) {
    CREW.work()
}

/// Starts a worker for every processor beyond this one; the number that
/// started. A refused spawn leaves the crew smaller, never wrong.
pub fn hire() -> u32 {
    let cpus = crate::memory::stat().map_or(1, |h| h.cpus_online as usize);
    for seat in SEATS.iter().take(cpus.saturating_sub(1).min(MOST)) {
        if seat.spawn(hand, 0).is_ok() {
            CREW.joined();
        }
    }
    CREW.hands()
}

/// What the crew has done since it was hired.
#[cfg(feature = "gate")]
pub fn counts() -> tide_engine::pool::Counts {
    CREW.counts()
}

/// The workers the rounds now take, and all the crew has.
#[cfg(feature = "gate")]
pub fn width() -> (u32, u32) {
    (CREW.width(), CREW.hands())
}

/// The pool of the engine: the crew, with this thread taking chunks too.
pub struct Hands;

impl Pool for Hands {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync)) {
        CREW.chunks(data, chunk_len, f)
    }
}
