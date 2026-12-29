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

//! When a CPU has stopped taking its timer, and the line another CPU says
//! of it. Every online CPU takes its tick at least every period, idle or
//! not, so one that took none for `STALL_NS` is held with interrupts off or
//! has no timer armed. Pure, so `kernel_proofs` holds it.

/// No tick for this long is a stalled CPU.
pub const STALL_NS: u64 = 2_000_000_000;

/// Room for the longest line `line` writes.
pub const LINE_MAX: usize = 96;

/// Whether a CPU last stamped at `last_ns` has stalled by `now_ns`. One
/// never stamped has not started ticking and is not judged.
pub const fn stalled(now_ns: u64, last_ns: u64) -> bool {
    last_ns != 0 && now_ns.saturating_sub(last_ns) >= STALL_NS
}

/// The line `cpu` is said with, into `out`, and its length: how long since
/// its tick, whether it halts with nothing to run, and the pid it runs, 0
/// for none. Written into a fixed buffer: the tick that says it may not
/// take the heap, whose lock the stalled CPU may hold.
pub fn line(out: &mut [u8; LINE_MAX], cpu: usize, since_ns: u64, idle: bool, pid: u32) -> usize {
    let mut n = 0;
    let mut put = |bytes: &[u8]| {
        for &b in bytes {
            if n < LINE_MAX {
                out[n] = b;
                n += 1;
            }
        }
    };
    put(b"[STALL] cpu=");
    put(dec(cpu as u64).as_slice());
    put(b" took no tick for ");
    put(dec(since_ns / 1_000_000).as_slice());
    put(if idle { b" ms, idle" } else { b" ms, busy" });
    put(b", running pid ");
    put(dec(u64::from(pid)).as_slice());
    n
}

/// The decimal digits of `n`, at the end of the array.
struct Dec {
    digits: [u8; 20],
    from: usize,
}

impl Dec {
    fn as_slice(&self) -> &[u8] {
        &self.digits[self.from..]
    }
}

fn dec(mut n: u64) -> Dec {
    let mut digits = [0u8; 20];
    let mut k = digits.len();
    loop {
        k -= 1;
        digits[k] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    Dec { digits, from: k }
}
