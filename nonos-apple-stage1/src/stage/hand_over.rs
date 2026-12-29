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

//! The handoff of the kernel: the facts the stage passes in x1, written by
//! `handoff_write`, with the ranges the kernel must keep.

use super::report::stop;
use super::stop::Stop;
use crate::admitted::Admitted;
use crate::adt::Adt;
use crate::boot_args::{self, BootArgs};
use crate::carry_evidence::Evidence;
use crate::carry_firmware::Firmware;
use crate::fbcon::Console;
use crate::firmware_modules::{MODULE_KIND_FIRMWARE_MANIFEST, MODULE_KIND_PAD_FIRMWARE};
use crate::handoff::MODULE_KIND_LOADER_MEASUREMENT as MEASUREMENT;
use crate::handoff::{Module, MODULE_KIND_BOOT_ROOT_RECORD as RECORD, MODULE_KIND_BOOT_TRAILER};
use crate::handoff_write;
use crate::machine::Machine;

/// What the handoff is written from.
pub(super) struct Handing<'a> {
    pub args: &'a BootArgs,
    pub adt: &'a Adt<'a>,
    pub m: &'a Machine,
    /// The image of the stage: its base and its end, bss included.
    pub stage: (u64, u64),
    pub args_at: u64,
    pub kernel: &'a Admitted<'a>,
    pub entry: u64,
    pub evidence: &'a Evidence,
    pub firmware: &'a Firmware,
    /// The measurement of the stage, None when it could not take one.
    pub measured: Option<&'a [u8; 32]>,
}

/// Write the handoff of the kernel (handoff_write.rs); its address, for x1.
pub(super) fn hand_over(con: &mut Option<Console>, h: &Handing) -> u64 {
    use crate::ram_map::{LOADER_DATA, RESERVED};
    let (args, stage) = (h.args, h.stage);
    let v = &args.video;
    let mut kept = [
        (stage.0, stage.1 - stage.0, LOADER_DATA),
        (h.args_at, boot_args::HEADER_LEN as u64, LOADER_DATA),
        (args.devtree, args.devtree_size, LOADER_DATA),
        (v.base, v.stride.saturating_mul(v.height), RESERVED),
        (0, 0, LOADER_DATA),
        (0, 0, LOADER_DATA),
        (0, 0, LOADER_DATA),
        (0, 0, LOADER_DATA),
    ];
    // The modules the check of the stage reads: the trailer and record
    // where the stage copied them, kept; the measurement inside the stage.
    // Then the firmware of the trackpad, copied and kept as they are.
    let (e, f) = (h.evidence, h.firmware);
    let blocks = [
        e.trailer.map(|b| (MODULE_KIND_BOOT_TRAILER, b)),
        e.record.map(|b| (RECORD, b)),
        h.measured.map(|m| (MEASUREMENT, (m.as_ptr() as u64, 32))),
        f.manifest.map(|b| (MODULE_KIND_FIRMWARE_MANIFEST, b)),
        f.trackpad.map(|b| (MODULE_KIND_PAD_FIRMWARE, b)),
    ];
    let (mut modules, mut n, mut k) = ([Module::default(); handoff_write::MAX_MODULES], 0, 4);
    for (kind, (base, size)) in blocks.into_iter().flatten() {
        modules[n] = Module { base, size, kind, reserved: 0 };
        n += 1;
        if kind != MEASUREMENT {
            kept[k] = (base, size, LOADER_DATA);
            k += 1;
        }
    }
    let drawn = con.as_ref().map_or(0, |c| c.drawn_bytes() as u64);
    let facts = handoff_write::Facts {
        entry: h.entry,
        kernel: h.kernel,
        seed: h.adt.path("/chosen").and_then(|n| n.prop("random-seed")),
        dram: (h.m.dram_base, h.m.dram_size),
        free: (args.top_of_kernel_data, args.phys_base.saturating_add(args.mem_size)),
        kept: &kept[..k],
        modules: &modules[..n],
        video: v,
        unix_ms: super::clock::unix_ms(h.adt),
        drawn_rows: drawn.checked_div(v.stride).unwrap_or(0),
    };
    match handoff_write::write(&facts) {
        Ok(at) => at,
        Err(handoff_write::Refused::NoSeed) => stop(con, Stop::NoSeed),
        Err(handoff_write::Refused::NoMap) => stop(con, Stop::NoHandoffMap),
    }
}
