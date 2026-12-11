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

//! Whether the vector registers of a thread survive the switches the kernel makes
//! while it waits. Not an isolation attempt, a correctness one: two processes
//! each fill sixteen registers with their own byte and yield to each other.
//! A register that comes back holding the byte of the sibling is a switch that did
//! not save it, and it is reported the way an escape is.

use crate::child_wait::wait;
use crate::report::{Report, Seen};
use crate::sys::call;

const FORK: u64 = 57;
const EXIT_GROUP: u64 = 231;
const ROUNDS: u32 = 300;

pub fn scan(r: &mut Report) {
    let what = registers();
    let child = call(FORK, [0; 6]);
    if child == 0 {
        let lost = rounds(0xC3).min(254);
        let _ = call(EXIT_GROUP, [lost as u64, 0, 0, 0, 0, 0]);
    }
    if child < 0 {
        r.check(what, Seen::Escaped(format!("fork failed, errno {}", -child)));
        return;
    }
    let mine = rounds(0x3C);
    let theirs = wait(child);
    match (mine, theirs) {
        (0, Some(0)) => r.check(what, Seen::Refused(0)),
        (m, t) => r.check(what, Seen::Escaped(format!("parent {m} of {ROUNDS}, child {t:?}"))),
    }
}

/// What a round fills: ymm0-15 or xmm0-15 on x86_64, v0-31 on arm64.
#[cfg(target_arch = "x86_64")]
fn registers() -> &'static str {
    match crate::state_regs::avx_usable() {
        true => "a sibling's bytes in ymm0-15",
        false => "a sibling's bytes in xmm0-15",
    }
}

#[cfg(target_arch = "aarch64")]
fn registers() -> &'static str {
    "a sibling's bytes in v0-31"
}

/// One round into `out`; the bytes it filled.
#[cfg(target_arch = "x86_64")]
fn round(pattern: &[u8; 32], out: &mut [u8; 512]) -> usize {
    if crate::state_regs::avx_usable() {
        // SAFETY: `avx_usable` confirmed AVX and its XCR0 state.
        unsafe { crate::state_regs::round_ymm(pattern, out) };
        512
    } else {
        crate::state_regs_sse::round_xmm(pattern, out);
        256
    }
}

#[cfg(target_arch = "aarch64")]
fn round(pattern: &[u8; 32], out: &mut [u8; 512]) -> usize {
    crate::state_regs_arm64::round_v(pattern, out);
    512
}

// Rounds whose read-back was not the byte this process wrote.
fn rounds(byte: u8) -> u32 {
    let pattern = [byte; 32];
    (0..ROUNDS)
        .filter(|_| {
            let mut out = [0u8; 512];
            let width = round(&pattern, &mut out);
            out[..width].iter().any(|b| *b != byte)
        })
        .count() as u32
}
