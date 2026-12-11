// NONOS Operating System (AGPL-3.0-or-later)
//! One fixed table into its kernel decoder, cut and gated as the kernel
//! parser cuts and gates it before the decoder sees it: FADT to 1024 bytes
//! (parser/fadt.rs), MADT and MCFG to MAX_TABLE_BYTES, IVRS to 64 KiB, and
//! DMAR and IVRS dropped on a bad checksum. The MADT per-structure readers
//! take raw pointers; what keeps them inside the table is `structures`, and
//! that is what is replayed here.

use crate::kernel::dmar_andd::{parse_andd, ANDD_TYPE};
use crate::kernel::dmar_parse::parse_drhd;
use crate::kernel::dmar_rmrr::{parse_rmrr, RMRR_TYPE};
use crate::kernel::dmar_scope::UnitScope;
use crate::kernel::dmar_walk::walk_structures;
use crate::kernel::fadt_decode::decode_fadt;
use crate::kernel::ivhd_scope::{spans, Span, MAX_SPANS};
use crate::kernel::ivrs_walk::{walk, MAX_AMD_IOMMUS};
use crate::kernel::madt_walk::structures;
use crate::kernel::mcfg_decode::windows;
use crate::outcome::Outcome::{self, Refused, Taken};

const MAX_TABLE_BYTES: usize = 1 << 20;
const MAX_FADT_BYTES: usize = 1024;
const MAX_IVRS_BYTES: usize = 64 * 1024;
const DRHD_TYPE: u16 = 0;

pub fn checksum_ok(t: &[u8]) -> bool {
    t.iter().fold(0u8, |s, b| s.wrapping_add(*b)) == 0
}

fn cut(t: &[u8], max: usize) -> &[u8] {
    &t[..t.len().min(max)]
}

pub fn fadt(t: &[u8]) -> Outcome {
    match decode_fadt(cut(t, MAX_FADT_BYTES)) {
        None => Refused("fadt-declined"),
        Some(f) => Taken(format!(
            "rev {} hw_reduced={} reset_reg={} 8042={}",
            t.get(8).copied().unwrap_or(0),
            f.is_hw_reduced(),
            f.has_reset_reg(),
            f.has_8042()
        )),
    }
}

pub fn madt(t: &[u8]) -> Outcome {
    let (mut n, mut cpus) = (0usize, 0usize);
    for s in structures(cut(t, MAX_TABLE_BYTES)) {
        n += 1;
        cpus += usize::from(matches!(s.first(), Some(0) | Some(9)));
    }
    if n == 0 {
        return Refused("madt-no-structures");
    }
    Taken(format!("{n} structures, {cpus} processor entries"))
}

pub fn mcfg(t: &[u8]) -> Outcome {
    let w = windows(cut(t, MAX_TABLE_BYTES));
    if w.is_empty() {
        return Refused("mcfg-no-windows");
    }
    let buses: u32 = w.iter().map(|x| u32::from(x.end_bus) - u32::from(x.start_bus) + 1).sum();
    Taken(format!("{} windows, {buses} buses", w.len()))
}

pub fn dmar(t: &[u8]) -> Outcome {
    if !checksum_ok(t) {
        return Refused("dmar-checksum");
    }
    let (mut units, mut declined, mut rmrr, mut andd) = (0usize, 0usize, 0usize, 0usize);
    let walked = walk_structures(cut(t, MAX_TABLE_BYTES), |kind, bytes| match kind {
        DRHD_TYPE => {
            let mut scope: UnitScope = UnitScope::EMPTY;
            if parse_drhd(bytes, &mut scope) {
                units += 1;
            } else {
                declined += 1;
            }
        }
        RMRR_TYPE => rmrr += usize::from(parse_rmrr(bytes).is_some()),
        ANDD_TYPE => andd += usize::from(parse_andd(bytes).is_some()),
        _ => {}
    });
    if walked.cut_short {
        return Refused("dmar-cut-short");
    }
    if units == 0 {
        return Refused("dmar-no-unit");
    }
    Taken(format!("{units} units ({declined} declined), {rmrr} RMRR, {andd} ANDD"))
}

pub fn ivrs(t: &[u8]) -> Outcome {
    if !checksum_ok(t) {
        return Refused("ivrs-checksum");
    }
    let bytes = cut(t, MAX_IVRS_BYTES);
    let mut found = [0u64; MAX_AMD_IOMMUS];
    let read = walk(bytes, &mut found);
    let mut covered = [Span { first: 0, last: 0, named: false }; MAX_SPANS];
    let n = spans(bytes, &mut covered);
    if read.found == 0 {
        return Refused("ivrs-no-iommu");
    }
    if !read.complete {
        return Refused("ivrs-incomplete");
    }
    Taken(format!("{} IOMMUs, {n} device spans", read.found))
}
