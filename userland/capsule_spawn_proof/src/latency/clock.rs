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

//! A cycle counter read in a few cycles, scaled to nanoseconds against
//! the monotonic clock of the std over 200 ms: the TSC on x86_64, the virtual counter
//! on aarch64; on any other target std clock itself.

use std::time::{Duration, Instant};

pub(crate) struct Clock {
    /// Nanoseconds a tick, times 2^32; 0 when the clock of the std is read instead.
    scale: u128,
    start: Instant,
}

fn ticks() -> Option<u64> {
    #[cfg(target_arch = "x86_64")]
    {
        let (lo, hi): (u32, u32);
        // SAFETY: rdtsc reads the time stamp counter into edx:eax and touches
        // no memory; ring 3 may run it unless CR4.TSD is set, which NONOS
        // leaves clear (the libc clock page reads it the same way).
        unsafe { core::arch::asm!("rdtsc", out("eax") lo, out("edx") hi, options(nomem, nostack)) };
        Some((u64::from(hi) << 32) | u64::from(lo))
    }
    #[cfg(target_arch = "aarch64")]
    {
        let v: u64;
        // SAFETY: CNTVCT_EL0 is the virtual counter, readable at EL0 when
        // the kernel sets CNTKCTL_EL1.EL0VCTEN, as NONOS does for the clock
        // page; the read touches no memory.
        unsafe { core::arch::asm!("mrs {}, cntvct_el0", out(reg) v, options(nomem, nostack)) };
        Some(v)
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        None
    }
}

impl Clock {
    pub(crate) fn calibrate() -> Clock {
        let start = Instant::now();
        let Some(t0) = ticks() else {
            return Clock { scale: 0, start };
        };
        std::thread::sleep(Duration::from_millis(200));
        let (t1, ns) = (ticks().unwrap_or(t0), start.elapsed().as_nanos());
        let scale = if t1 > t0 { (ns << 32) / u128::from(t1 - t0) } else { 0 };
        Clock { scale, start }
    }

    pub(crate) fn source(&self) -> &'static str {
        if self.scale == 0 {
            "std"
        } else if cfg!(target_arch = "x86_64") {
            "tsc"
        } else {
            "cntvct"
        }
    }

    /// Now, in the units of this clock.
    pub(crate) fn now(&self) -> u64 {
        match (self.scale, ticks()) {
            (0, _) | (_, None) => self.start.elapsed().as_nanos() as u64,
            (_, Some(t)) => t,
        }
    }

    /// The nanoseconds between two `now` readings.
    pub(crate) fn ns(&self, from: u64, to: u64) -> u64 {
        let d = u128::from(to.saturating_sub(from));
        if self.scale == 0 {
            d as u64
        } else {
            ((d * self.scale) >> 32) as u64
        }
    }
}
