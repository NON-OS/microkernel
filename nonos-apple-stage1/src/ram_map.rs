// NONOS Operating System (AGPL-3.0-or-later)
//! The memory map the stage hands the kernel, in the EFI terms of the loader:
//! with a handoff, the kernel takes free RAM from this map alone
//! (src/arch/aarch64/boot/memory/ram.rs), so it is what keeps the
//! framebuffer, the stage pages and the memory of iBoot out of its hands.
//!
//! DRAM below the window iBoot leaves free and above it is Reserved. Inside
//! the window, each kept range is cut out, rounded out to whole pages, and
//! what lies between is Conventional. Pure, so it is held on the host
//! (apple_stage1_proofs).

/// The page of the mapthose of , UEFI.
pub const PAGE: u64 = 0x1000;
/// UEFI memory types and the write-back attribute the kernel asks of
/// free memory (efi_runs.rs).
pub const RESERVED: u32 = 0;
pub const LOADER_DATA: u32 = 2;
pub const CONVENTIONAL: u32 = 7;
pub const WB: u64 = 1 << 3;
/// The most kept ranges the stage passes, and so the most runs a map holds:
/// one before and after each, and the Reserved ends.
pub const MAX_KEPT: usize = 8;
pub const MAX_RUNS: usize = 2 * MAX_KEPT + 3;

/// `[start, end)` of one type; `end` is page aligned, or the end of DRAM.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub kind: u32,
    pub start: u64,
    pub end: u64,
}

impl Run {
    /// Whole pages, the last one partial when DRAM ends inside it.
    pub fn pages(&self) -> u64 {
        (self.end - self.start).div_ceil(PAGE)
    }

    /// Write-back for RAM the kernel may map, none for Reserved.
    pub fn attribute(&self) -> u64 {
        if self.kind == RESERVED {
            0
        } else {
            WB
        }
    }
}

/// A range to keep, `(base, len, kind)`: Loader Data for what the kernel
/// still reads (the stage pages), Reserved for what it must not map as
/// RAM (the framebuffer). Where kept ranges overlap, Reserved wins.
pub type Kept = (u64, u64, u32);

pub struct Map {
    runs: [Run; MAX_RUNS],
    len: usize,
}

impl Map {
    pub fn runs(&self) -> &[Run] {
        &self.runs[..self.len]
    }

    fn push(&mut self, kind: u32, start: u64, end: u64) {
        if start >= end {
            return;
        }
        match self.len.checked_sub(1).map(|i| &mut self.runs[i]) {
            Some(last) if last.kind == kind && last.end == start => last.end = end,
            _ => {
                self.runs[self.len] = Run { kind, start, end };
                self.len += 1;
            }
        }
    }
}

/// The map of DRAM `dram` (base, size) with `free` (start, end) the window
/// iBoot leaves and `kept` cut out of it. None when the window holds no
/// whole page, the end of DRAM does not fit, or more than MAX_KEPT are given.
pub fn build(dram: (u64, u64), free: (u64, u64), kept: &[Kept]) -> Option<Map> {
    let dram_end = dram.0.checked_add(dram.1)?;
    let lo = free.0.max(dram.0).checked_add(PAGE - 1)? & !(PAGE - 1);
    let hi = free.1.min(dram_end) & !(PAGE - 1);
    if lo >= hi || kept.len() > MAX_KEPT {
        return None;
    }
    // Each kept range rounded out to pages and held to the window.
    let mut cut = [Run::default(); MAX_KEPT];
    let mut n = 0;
    for &(base, len, kind) in kept {
        let end = base.saturating_add(len).saturating_add(PAGE - 1) & !(PAGE - 1);
        let (s, e) = ((base & !(PAGE - 1)).max(lo), end.min(hi));
        if len > 0 && s < e {
            cut[n] = Run { kind, start: s, end: e };
            n += 1;
        }
    }
    let cut = &mut cut[..n];
    cut.sort_unstable_by_key(|r| r.start);
    let mut map = Map { runs: [Run::default(); MAX_RUNS], len: 0 };
    map.push(RESERVED, dram.0, lo);
    let mut at = lo;
    let mut i = 0;
    while i < cut.len() {
        // Merge every range that starts before this group ends.
        let (start, mut end, mut kind) = (cut[i].start.max(at), cut[i].end, cut[i].kind);
        i += 1;
        while i < cut.len() && cut[i].start < end {
            end = end.max(cut[i].end);
            kind = if cut[i].kind == RESERVED { RESERVED } else { kind };
            i += 1;
        }
        map.push(CONVENTIONAL, at, start);
        map.push(kind, start, end);
        at = at.max(end);
    }
    map.push(CONVENTIONAL, at, hi);
    map.push(RESERVED, hi, dram_end);
    Some(map)
}
