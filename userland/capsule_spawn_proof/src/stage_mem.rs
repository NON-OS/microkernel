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

//! What the stage checks read of the machine, from `MkProcStat`: the free
//! frames, the kernel heap in use and the CPUs online from its header, and
//! the parents of the `stage_pad` children from its entries. The kernel
//! prints the exact figures in `[STAGE] idle free=F low=L entries=0 lost=X`,
//! which the boot lane reads; these let each check judge itself here too.

use std::time::{Duration, Instant};

use crate::raw::{call4, tag4};
use crate::stage_wire::alive;

const MPST: u64 = tag4(b"MPST");
/// The header and entry sizes of version 4 (libc slice/bytes.rs).
const HEADER: usize = 184;
const ENTRY: usize = 136;
const ENTRIES: usize = 512;
/// Offsets of `mem_free_kb`, `heap_used_kb` and `cpus_online` in the header, and
/// of `name_len`, name and ppid in an entry (libc `procstat_header.rs`, `procstat.rs`).
const FREE_KB: usize = 56;
const HEAP_KB: usize = 64;
const CPUS: usize = 128;
const NAME_LEN: usize = 5;
const NAME: usize = 40;
const PPID: usize = 64;
/// What other processes take and give back meanwhile: a quarter of a run
/// of `stage_pad` in frames, and less than the records of two calls in KiB.
pub const SLACK_FRAMES: u64 = 1_024;
pub const SLACK_HEAP_KB: u64 = 512;

#[derive(Clone, Copy, Debug)]
pub struct Mem {
    pub free_frames: u64,
    pub heap_kb: u64,
    pub cpus: u64,
}

fn word(buf: &[u8], at: usize, len: usize) -> u64 {
    let mut b = [0u8; 8];
    buf.get(at..at + len).map_or(0, |s| {
        b[..len].copy_from_slice(s);
        u64::from_le_bytes(b)
    })
}

fn table(entries: usize) -> Option<(Vec<u8>, usize)> {
    let mut buf = vec![0u8; HEADER + entries * ENTRY];
    let n = call4(MPST, buf.as_mut_ptr() as u64, entries as u64, 0, 0);
    Some((buf, usize::try_from(n).ok()?.min(entries)))
}

pub fn now() -> Option<Mem> {
    let (buf, _) = table(1)?;
    let (free_frames, heap_kb) = (word(&buf, FREE_KB, 8) / 4, word(&buf, HEAP_KB, 8));
    Some(Mem { free_frames, heap_kb, cpus: word(&buf, CPUS, 4) })
}

/// The `stage_pad` processes whose parent is no longer alive: a child the
/// kernel linked to a parent it did not check, never reparented.
pub fn orphans() -> Option<usize> {
    let (buf, n) = table(ENTRIES)?;
    let entry = |i: usize| buf.get(HEADER + i * ENTRY..HEADER + (i + 1) * ENTRY);
    let pad = |e: &[u8]| {
        let len = usize::from(e[NAME_LEN]).min(24);
        e[NAME..NAME + len].windows(9).any(|w| w == b"stage_pad")
    };
    let dead = |e: &[u8]| !alive(u32::try_from(word(e, PPID, 4)).unwrap_or(0));
    Some((0..n).filter_map(entry).filter(|e| pad(e) && dead(e)).count())
}

pub fn lost_frames(before: Mem, after: Mem) -> u64 {
    before.free_frames.saturating_sub(after.free_frames)
}

pub fn grown_heap_kb(before: Mem, after: Mem) -> u64 {
    after.heap_kb.saturating_sub(before.heap_kb)
}

pub fn back(before: Mem, after: Mem) -> bool {
    lost_frames(before, after) <= SLACK_FRAMES && grown_heap_kb(before, after) <= SLACK_HEAP_KB
}

/// Wait up to `wait` for the frames and the heap to come back within their
/// slack of `before`: the drain zeroes a dying run a unit a tick per CPU.
pub fn settle(before: Mem, wait: Duration) -> Option<Mem> {
    let until = Instant::now() + wait;
    loop {
        let m = now()?;
        if back(before, m) || Instant::now() >= until {
            return Some(m);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}
