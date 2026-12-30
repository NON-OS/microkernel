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
//! Whether the disk carries a model, before anything is opened: each of
//! its files is on the data volume already (MkDataStat gives its size),
//! laid as a disk-plan import of its size (MkDataImportRead answers
//! ENOENT when the plan holds no single import of that size, before it
//! reads or lends anything), or on a models drive this capsule may read.
//! A file is missing only when all three say no; any other volume or plan
//! answer counts as present, so the open that follows decides as before.
//! A class with a missing member gives way to the largest smaller class
//! whose members are all on the disk, inside the heap already made.

use crate::drive::{Kernel, ModelDrive};
use crate::memory::Sized;
use crate::sizing::{heap_bytes, model_bytes};
use crate::stats::note;
use alloc::format;
use nonos_libc::{mk_cap_check, mk_data_import_read, mk_data_stat, mk_getpid};
use tide_abi::errno::ENOENT;
use tide_engine::catalogue::MODELS;
use tide_engine::tiers::{Class, CLASSES};

/// DriveModels, the right to read the models drive (abi/caps.toml).
const DRIVE_MODELS: u64 = 0x0002_0000_0000_0000;

/// `sized` with its class kept when the disk carries every member, else
/// the largest smaller class the disk carries whole, else no class; one
/// line for each class passed over.
pub fn settle(sized: Sized) -> Sized {
    let Some(first) = sized.class else { return sized };
    let Ok(room) = heap_bytes(first) else { return sized };
    for class in CLASSES.iter().rev() {
        if !heap_bytes(class).is_ok_and(|h| h <= room) {
            continue;
        }
        match lacks(class) {
            None => {
                let budget = model_bytes(class).map_or(sized.budget, |b| b as usize);
                return Sized {
                    budget: budget.min(sized.budget),
                    class: Some(class),
                    reserved: sized.reserved,
                };
            }
            Some((tier, file)) => note(
                format!("[TIDE] class {}: skipped, {tier} is not on this disk: {file} is no volume file, no plan import of its size and on no models drive\n", class.name)
                    .as_bytes(),
            ),
        }
    }
    note(b"[TIDE] class: none carried whole by this disk; every model rides the tide\n");
    Sized { budget: sized.budget, class: None, reserved: sized.reserved }
}

/// The first member of `class` the disk lacks, with its missing file.
fn lacks(class: &Class) -> Option<(&'static str, &'static str)> {
    class.members.iter().find_map(|m| missing(m.tier).map(|f| (m.tier, f)))
}

/// The first file of `tier` the disk does not carry, or None when it
/// carries them all or the set does not name the tier.
pub fn missing(tier: &str) -> Option<&'static str> {
    let files = MODELS.iter().filter(|e| e.tier == tier);
    files
        .into_iter()
        .find(|e| absent(&crate::volume::name(e.file), e.bytes, e.digest()))
        .map(|e| e.file)
}

fn absent(name: &[u8], bytes: u64, sha256: Option<[u8; 32]>) -> bool {
    let enoent = i64::from(ENOENT);
    // On the volume already, imported at an earlier open.
    if mk_data_stat(name) != enoent {
        return false;
    }
    // A plan import of its size: a read of no bytes into no surface, which
    // the kernel answers ENOENT for only when no import has the size.
    if mk_data_import_read(0, bytes, 0, 0) != enoent {
        return false;
    }
    // On the signed models drive, where this capsule may read it.
    let Some(sha) = sha256 else { return false };
    if mk_cap_check(mk_getpid(), DRIVE_MODELS) {
        if let Ok(Some(_)) = ModelDrive::find(Kernel, &[(bytes, sha)]) {
            return false;
        }
    }
    true
}
