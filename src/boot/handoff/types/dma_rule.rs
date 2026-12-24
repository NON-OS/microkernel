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

//! What the kernel takes from a DMA hand-off (dma.rs), checked whole before
//! any of it is used. A record that breaks a rule is refused, with the rule
//! it broke; under the Hardened profile an endpoint that would not stop is a
//! refusal too. Pure, and proven on the host (kernel_proofs::dma_handoff).

use super::dma::{
    DmaHandoff, DMA_FLAG_OVERFLOW, DMA_HANDOFF_MAGIC, DMA_PREBOOT_UNREADABLE, DMA_REASON_BOOT_DISK,
    DMA_REASON_SCANOUT, DMA_REASON_UNSTOPPED, MAX_DMA_MASTERS,
};

pub use super::dma_verdict::{DmaAccepted, DmaRefusal, DmaVerdict};

const PAGE: u64 = 4096;

/// The verdict on `rec`. `present`: the DMA_HANDOFF flag. `fb`: the boot
/// framebuffer, base and size, when there is one. `hardened`: the profile.
/// `chipset`: whether a segment, bus and devfn is a chipset bridge, which
/// no UNSTOPPED entry counts against (dma_plan.rs).
pub fn check(
    present: bool,
    rec: &DmaHandoff,
    fb: Option<(u64, u64)>,
    hardened: bool,
    chipset: impl Fn((u16, u8, u8)) -> bool,
) -> DmaVerdict {
    if !present {
        return DmaVerdict::Absent;
    }
    match accepted(rec, fb, hardened, chipset) {
        Ok(a) => DmaVerdict::Accepted(a),
        Err(r) => DmaVerdict::Refused(r),
    }
}

fn accepted(
    rec: &DmaHandoff,
    fb: Option<(u64, u64)>,
    hardened: bool,
    chipset: impl Fn((u16, u8, u8)) -> bool,
) -> Result<DmaAccepted, DmaRefusal> {
    if rec.magic != DMA_HANDOFF_MAGIC {
        return Err(DmaRefusal::Magic);
    }
    if rec.preboot > DMA_PREBOOT_UNREADABLE {
        return Err(DmaRefusal::Preboot);
    }
    if rec.flags & !DMA_FLAG_OVERFLOW != 0 || rec.reserved != 0 {
        return Err(DmaRefusal::Reserved);
    }
    let count = usize::from(rec.count);
    let overflow = rec.flags & DMA_FLAG_OVERFLOW != 0;
    if count > MAX_DMA_MASTERS || (overflow && count != MAX_DMA_MASTERS) {
        return Err(DmaRefusal::Count);
    }
    let (used, rest) = rec.masters.split_at(count);
    if rest.iter().any(|m| *m != Default::default()) {
        return Err(DmaRefusal::Reserved);
    }
    let mut owners = 0u8;
    let mut unstopped = 0u8;
    let mut disks = 0u8;
    for (i, m) in used.iter().enumerate() {
        if m.reserved != [0; 3] {
            return Err(DmaRefusal::Reserved);
        }
        match m.reason {
            DMA_REASON_SCANOUT => owners += 1,
            DMA_REASON_UNSTOPPED => {
                unstopped += u8::from(!chipset((m.segment, m.bus, m.devfn)));
            }
            DMA_REASON_BOOT_DISK => disks += 1,
            _ => return Err(DmaRefusal::Reason),
        }
        let same =
            |o: &super::dma::DmaMaster| (o.segment, o.bus, o.devfn) == (m.segment, m.bus, m.devfn);
        if used[..i].iter().any(same) {
            return Err(DmaRefusal::Duplicate);
        }
    }
    if disks > 1 {
        return Err(DmaRefusal::BootDisks);
    }
    let scanout = scanout(rec, fb, owners)?;
    if hardened && unstopped > 0 {
        return Err(DmaRefusal::Unstopped);
    }
    Ok(DmaAccepted { entries_trusted: !overflow, unstopped, scanout, preboot: rec.preboot })
}

/// The scanout range: none when its length is 0 (the loader could not tell
/// the owner), else exactly the framebuffer rounded out to whole pages, with
/// at least one scanout endpoint listed.
fn scanout(
    rec: &DmaHandoff,
    fb: Option<(u64, u64)>,
    owners: u8,
) -> Result<Option<(u64, u64)>, DmaRefusal> {
    if rec.scanout_len == 0 {
        return if rec.scanout_base == 0 { Ok(None) } else { Err(DmaRefusal::Scanout) };
    }
    let (ptr, size) = fb.ok_or(DmaRefusal::Scanout)?;
    let end =
        ptr.checked_add(size).and_then(|e| e.checked_add(PAGE - 1)).ok_or(DmaRefusal::Scanout)?;
    let (base, end) = (ptr & !(PAGE - 1), end & !(PAGE - 1));
    if owners == 0 || size == 0 || rec.scanout_base != base || rec.scanout_len != end - base {
        return Err(DmaRefusal::Scanout);
    }
    Ok(Some((base, end - base)))
}
