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

//! A power cut on a disk with a write cache. Between two flushes the disk
//! may put down any of the sectors it took, in any order; a flush puts down
//! all of them. The kernel flushes around every write to the table
//! (src/syscall/microkernel/store_order.rs), and the shim does as it does.

use nonos_libc::disk::{self, Event};

use super::blk::error::BlkError;
use super::run::{digests, load_counting, Loaded};

type Sector = (u64, [u8; 512]);

/// The sectors `op` writes, split at each flush: what a cut can find on the
/// medium is every group before one, and some of that one.
fn groups(op: &dyn Fn()) -> Vec<Vec<Sector>> {
    disk::record();
    op();
    let mut out = vec![Vec::new()];
    for event in disk::take_log() {
        match event {
            Event::Write(lba, bytes) => out.last_mut().expect("a group").push((lba, bytes)),
            Event::Flush => out.push(Vec::new()),
        }
    }
    out.retain(|g| !g.is_empty());
    out
}

/// A fixed stream of choices, so a failure names a subset that recurs.
struct Pick(u64);

impl Pick {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Which sectors of a group of `n` a cut lets down: every subset for a small
/// group; for a larger one, none, all, each alone, all but each, every
/// prefix and suffix, and 64 more from a fixed seed.
fn subsets(n: usize) -> Vec<Vec<bool>> {
    if n <= 10 {
        return (0..1u32 << n).map(|m| (0..n).map(|i| m >> i & 1 == 1).collect()).collect();
    }
    let mut out = vec![vec![false; n], vec![true; n]];
    for k in 0..n {
        out.push((0..n).map(|i| i == k).collect());
        out.push((0..n).map(|i| i != k).collect());
        out.push((0..n).map(|i| i < k).collect());
        out.push((0..n).map(|i| i >= k).collect());
    }
    let mut pick = Pick(0x9E37_79B9_7F4A_7C15 ^ n as u64);
    for _ in 0..64 {
        out.push((0..n).map(|_| pick.next() & 1 == 1).collect());
    }
    out
}

/// What a boot finds after `op` is cut at any point, with the cache having
/// put down any part of what it held. `check` gets the group the cut fell in,
/// the subset that landed, and the load of the next boot.
pub fn every_landing(op: &dyn Fn(), check: &dyn Fn(usize, &[bool], Result<Loaded, BlkError>)) {
    let before = disk::image();
    let groups = groups(op);
    assert!(!groups.is_empty(), "the op wrote nothing to cut");
    for (g, group) in groups.iter().enumerate() {
        for landed in subsets(group.len()) {
            disk::restore(&before);
            for (lba, bytes) in groups[..g].iter().flatten() {
                disk::put(*lba, bytes);
            }
            for ((lba, bytes), down) in group.iter().zip(&landed) {
                if *down {
                    disk::put(*lba, bytes);
                }
            }
            let got = load_counting().map(|(files, refused)| (digests(&files), refused));
            check(g, &landed, got);
        }
    }
    disk::restore(&before);
    op();
}
