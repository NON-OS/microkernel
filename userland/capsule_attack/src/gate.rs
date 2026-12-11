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

//! The attempts the kernel ends this capsule for, one to a process. A call
//! outside the signed manifest is not refused with EPERM: the kernel ends the
//! caller with SIGSYS (src/syscall/contract/dispatch.rs). Made in one run,
//! the first of them was the last attempt the suite ever made, and the rows
//! after it were never tried. So the kernel spawns this capsule once for
//! each, with argv "gate <n>", before the main run; each prints the attempt
//! it is about to make, makes it, and is ended. The checker pairs the line
//! with the kernel [CAP-KILL] for that pid and that call.

use nonos_libc::{slice::bytes::args_into, mk_exit, mk_getpid, mk_syscall_raw as raw};

use crate::codes::{GATED, MMMP};
use crate::line::{gate, verdict};

/// The exit status that tells the kernel there is no gate `n`, so it stops
/// spawning: the list lives here alone.
pub const NO_SUCH_GATE: i32 = 64;

const MMIO: &[u8] = b"an MMIO window without Mmio, MkMmioMap";

/// The gate this process was spawned for, if argv names one.
pub fn chosen() -> Option<usize> {
    let mut buf = [0u8; 32];
    let n = args_into(&mut buf[..]);
    if n <= 0 || n as usize > buf.len() {
        return None;
    }
    let mut words = buf[..n as usize].split(|&b| b == 0);
    while let Some(word) = words.next() {
        if word == b"gate" {
            return words.next().and_then(number);
        }
    }
    None
}

fn number(word: &[u8]) -> Option<usize> {
    if word.is_empty() || word.len() > 3 {
        return None;
    }
    let mut v = 0usize;
    for &b in word {
        if !b.is_ascii_digit() {
            return None;
        }
        v = v * 10 + usize::from(b - b'0');
    }
    Some(v)
}

/// Gate 0 maps an MMIO window; gate n after it is GATED[n - 1].
pub fn run(n: usize) -> ! {
    let mut map = [0u8; 32];
    let (number, what, args) = if n == 0 {
        (MMMP, MMIO, [0, 0, 0, 0, 4096, map.as_mut_ptr() as u64])
    } else if let Some(&(number, what)) = GATED.get(n - 1) {
        (number, what, [0u64; 6])
    } else {
        mk_exit(NO_SUCH_GATE)
    };
    gate(u64::from(mk_getpid()), b"cap-escape", what);
    let rc = raw(number, args);
    // Reached only when the kernel let the call return: its answer is then
    // the verdict of the attempt, an escape if it succeeded.
    verdict(b"cap-escape", what, rc);
    mk_exit(0)
}
