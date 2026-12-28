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

//! What KVM says of the time it took from a CPU: which leaf holds its
//! features, the value that names a record to it, and the read of that
//! record. Pure, so the proof crate holds each to the KVM documentation
//! (Documentation/virt/kvm/x86/msr.rst, MSR_KVM_STEAL_TIME).

use super::leaves::{Leaves, LEAF_ALT, LEAF_BASE};

/// The KVM signature, at the base leaf or, with Hyper-V enlightenments on,
/// at the alternate one.
pub(super) const KVM_SIG: [u8; 12] = *b"KVMKVMKVM\0\0\0";
/// MSR_KVM_STEAL_TIME: the guest physical address of the record of this
/// CPU, its low bit the enable.
pub(super) const MSR_STEAL_TIME: u32 = 0x4b56_4d03;
/// KVM_FEATURE_STEAL_TIME, in EAX of the features leaf.
pub(super) const FEATURE_STEAL_TIME: u32 = 1 << 5;
/// A record is 64 bytes, on a 64-byte boundary, inside one page.
pub(super) const AREA_BYTES: usize = 64;
/// The records one page holds: the CPUs whose steal is read.
pub(super) const AREAS: usize = 4096 / AREA_BYTES;
/// Byte offsets of the steal count and of the version in a record.
pub(super) const STEAL_AT: usize = 0;
pub(super) const VERSION_AT: usize = 8;
/// Reads of a record before one is taken as unsettled.
pub(super) const TRIES: u32 = 8;

/// The leaf whose EAX holds the KVM features, when KVM signs this boot.
pub(super) fn features_leaf(l: &Leaves) -> Option<u32> {
    if !l.present || l.max < LEAF_BASE {
        return None;
    }
    if Leaves::bytes(l.sig) == KVM_SIG {
        return (l.max > LEAF_BASE).then_some(LEAF_BASE + 1);
    }
    if Leaves::bytes(l.alt) == KVM_SIG {
        return Some(LEAF_ALT + 1);
    }
    None
}

/// Whether the features offer a steal record.
pub(super) fn offers(features: u32) -> bool {
    features & FEATURE_STEAL_TIME != 0
}

/// The record of `cpu` in the page, by byte offset; none past the page.
pub(super) fn area_of(cpu: usize) -> Option<usize> {
    (cpu < AREAS).then_some(cpu * AREA_BYTES)
}

/// The MSR value that names the record at `phys` and turns it on; none for
/// an address KVM would refuse.
pub(super) fn msr_value(phys: u64) -> Option<u64> {
    (phys != 0 && phys % AREA_BYTES as u64 == 0).then_some(phys | 1)
}

/// The steal count, in nanoseconds, from `look`, which reads the version,
/// the count and the version again. An odd version is a record being
/// written, and two that differ are a write between the reads: both are read
/// again, `tries` times at most.
pub(super) fn read(mut look: impl FnMut() -> (u32, u64, u32), tries: u32) -> Option<u64> {
    for _ in 0..tries {
        let (before, steal, after) = look();
        if before % 2 == 0 && before == after {
            return Some(steal);
        }
    }
    None
}
