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

//! Whole machines for the boot DMA pass and the claim after it: the
//! loader's record absent, trusted, overflowed or broken; the pass run as
//! at boot where the rule accepts the record; then the disk's claim asked
//! of the kernel's claim rule with the group and aliases the walk finds.

use super::super::dma_handoff::dma::{DmaHandoff, DMA_FLAG_OVERFLOW};
use super::super::dma_handoff::dma_pass::DmaHw;
use super::super::dma_handoff::dma_rule::{check, DmaVerdict};
use super::super::dma_handoff::machines::{machine, record, Function, Key, Machine};
use super::super::dma_handoff::pass_tests::pass;
use super::boot_blocked_rule::claim_refused;

#[derive(Clone, Copy, Debug)]
pub(super) enum Rec {
    Absent,
    Trusted,
    Overflowed,
    Broken,
}

pub(super) const ALL: [Rec; 4] = [Rec::Absent, Rec::Trusted, Rec::Overflowed, Rec::Broken];

/// The machine after boot: the pass run if the record is accepted.
/// `listed`: the UNSTOPPED entries of a trusted record.
pub(super) fn boot(
    funcs: Vec<Function>,
    fb: Option<(u64, u64)>,
    rec: Rec,
    listed: &[Key],
) -> Machine {
    let entries: Vec<_> = listed.iter().map(|&(s, b, d)| (s, b, d, 2u8)).collect();
    let r: DmaHandoff = match rec {
        Rec::Trusted => record(&entries, (0, 0)),
        Rec::Overflowed => {
            let full: Vec<_> = (0..16u8).map(|i| (0x7000u16, i, 0u8, 2u8)).collect();
            let mut r = record(&full, (0, 0));
            r.flags = DMA_FLAG_OVERFLOW;
            r
        }
        Rec::Absent | Rec::Broken => {
            let mut r = record(&entries, (0, 0));
            r.magic ^= u32::from(matches!(rec, Rec::Broken));
            r
        }
    };
    let mut m = machine(funcs, vec![], fb, r);
    let present = !matches!(rec, Rec::Absent);
    match check(present, &m.rec, m.fb, false, |_| false) {
        DmaVerdict::Accepted(_) => {
            pass(&mut m);
        }
        DmaVerdict::Refused(_) => assert!(matches!(rec, Rec::Broken), "{rec:?} refused"),
        DmaVerdict::Absent => assert!(matches!(rec, Rec::Absent)),
    }
    m
}

/// Whether the kernel's claim rule admits a claim on `own`, whose DMA
/// carries `requester`, with `group` and `aliases` on segment 0.
pub(super) fn admitted(
    m: &Machine,
    (own, requester): (Key, Key),
    group: &[(u8, u8, u8)],
    aliases: &[(u8, u8, u8)],
) -> bool {
    let chipset = |k: Key| m.funcs.iter().any(|f| f.ep.key() == k && f.ep.chipset_bridge());
    claim_refused((own, requester), aliases, group, |k| m.blocked(k), chipset).is_none()
}
