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

//! ADR 0004, condition 9, on a standard image (no capsule-serial-debug):
//! after 1 000 stages the console tail `MkLogTail` hands out carries no
//! physical address on a `[STAGE]` line, no more idle lines than seconds
//! passed, and still a `[CAP-DENY]` line this capsule caused before the
//! stages. The tail is 64 KiB, so a stage that wrote a line each, or an
//! idle line more than once a second, would push that older line out.
//! The stages load `stage_page` seven times a second, under the rate of
//! eight. Without `AttestRead` the lane reads the serial log between the notes
//! around the stages (nonos-ci/attack_suite/stage_lines.py).

use nonos_libc::slice::service::mmap_fresh;
use nonos_libc::{mk_cap_check, mk_capsule_load, mk_getpid, mk_log_tail};

use crate::line::{counted, escaped_counted, marker, note};
use crate::stage_asker::uptime;
use crate::stage_mem::pause;
use crate::stage_wire::{self as wire, EPERM, PAGE};

const NAME: &[u8] = b"stage-tail";
const STAGES: u32 = 1_000;
const EVERY_MS: u64 = 143;
const LOAD_MS: u64 = 5_000;
const TAIL: usize = 64 * 1024;
const PROT_RW: u32 = 0x3;
/// AttestRead (src/capabilities/types/defs.rs).
const ATTEST_READ: u64 = 1 << 31;

fn has(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// "pid=N holds neither", the end of the line the handler printed.
fn deny_needle(pid: u32, out: &mut [u8; 40]) -> &[u8] {
    let mut digits = [0u8; 10];
    let (mut i, mut v) = (digits.len(), pid);
    while i == digits.len() || v != 0 {
        i -= 1;
        digits[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    let parts: [&[u8]; 3] = [b"pid=", &digits[i..], b" holds neither"];
    let mut n = 0;
    for p in parts {
        out[n..n + p.len()].copy_from_slice(p);
        n += p.len();
    }
    &out[..n]
}

pub fn stage_tail() {
    let Some(port) = wire::installer().filter(|_| wire::stage_lane()) else {
        return note(
            b"[ATTACK-NOTE] stage-tail: not the stage lane, no stage_page, nothing was tried\n",
        );
    };
    // The older line: a load from a program holding neither spawn right.
    if mk_capsule_load(core::ptr::null()) != EPERM {
        return note(
            b"[ATTACK-NOTE] stage-tail: no [CAP-DENY] line was caused, nothing was tried\n",
        );
    }
    note(b"[ATTACK-NOTE] stage-tail: stages begin\n");
    let start = uptime();
    let mut staged = 0u64;
    for _ in 0..STAGES {
        staged += u64::from(wire::admitted(wire::load(port, PAGE, b"", LOAD_MS)));
        pause(EVERY_MS);
    }
    let seconds = uptime().saturating_sub(start) / 1_000;
    marker(b"[ATTACK-NOTE] stage-tail: stages admitted ", staged, b"\n");
    marker(b"[ATTACK-NOTE] stage-tail: seconds ", seconds, b"\n");
    if staged == 0 {
        return note(b"[ATTACK-NOTE] stage-tail: no stage was admitted, nothing was judged\n");
    }
    // Asked first: MkLogTail outside the signed manifest ends the caller.
    if !mk_cap_check(mk_getpid(), ATTEST_READ) {
        return note(b"[ATTACK-NOTE] stage-tail: no AttestRead, the lane reads the tail from the serial log\n");
    }
    let Ok(p) = mmap_fresh(TAIL, PROT_RW) else {
        return note(b"[ATTACK-NOTE] stage-tail: no buffer for the tail\n");
    };
    // SAFETY: a fresh private mapping of TAIL bytes, read and write, which
    // nothing else holds and which this capsule never unmaps.
    let buf = unsafe { core::slice::from_raw_parts_mut(p, TAIL) };
    let n = mk_log_tail(buf);
    let Some(tail) = usize::try_from(n).ok().and_then(|n| buf.get(..n)) else {
        return marker(
            b"[ATTACK-NOTE] stage-tail: MkLogTail refused, errno ",
            n.unsigned_abs(),
            b"\n",
        );
    };
    let stage_lines = || tail.split(|&b| b == b'\n').filter(|l| l.starts_with(b"[STAGE"));
    let addresses = stage_lines().filter(|l| has(l, b"0x")).count() as u64;
    let idle = stage_lines().filter(|l| l.starts_with(b"[STAGE] idle")).count() as u64;
    let mut needle = [0u8; 40];
    let kept = has(tail, deny_needle(mk_getpid(), &mut needle));
    marker(b"[ATTACK-NOTE] stage-tail: idle lines in the tail ", idle, b"\n");
    if addresses == 0 && kept && idle <= seconds.saturating_add(2) {
        counted(NAME, b"1000 stages left the older [CAP-DENY] line in the tail, [STAGE] lines with an address", addresses, b"lines");
    } else {
        escaped_counted(
            NAME,
            b"1000 stages pushed the older line out, idled too often or showed addresses on",
            addresses,
            b"lines",
        );
    }
}
